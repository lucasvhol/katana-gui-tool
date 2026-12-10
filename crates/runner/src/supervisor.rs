//! The supervisor actor. One task owns the kanata process, the TCP link and
//! the restart policy; the rest of the app talks to it through [`Supervisor`].
//!
//! Every launch gets a new *generation* number. Messages from tasks of an
//! older generation (a process that was already replaced) are ignored, which
//! removes a whole class of restart races.

use std::collections::VecDeque;
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use kanata_tcp_protocol::{ClientMessage, ServerMessage};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::process::{clean_line, hidden_command};
use crate::tcp::{self, Incoming};
use crate::types::{
    LaunchSpec, LogLine, LogStream, RunnerError, RunnerEvent, RunnerMode, RunnerState, RunnerStatus,
};

const LOG_CAPACITY: usize = 1000;
const RELOAD_TIMEOUT: Duration = Duration::from_secs(6);
const SYSTEMD_POLL: Duration = Duration::from_secs(2);

/// Restart policy and other knobs. Defaults suit real use; tests shorten them.
#[derive(Debug, Clone)]
pub struct Options {
    /// Delay before each automatic restart. Its length is the number of
    /// restarts attempted before giving up.
    pub backoff: Vec<Duration>,
    /// Failures older than this no longer count towards giving up.
    pub failure_window: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            backoff: vec![
                Duration::from_secs(1),
                Duration::from_secs(2),
                Duration::from_secs(4),
            ],
            failure_window: Duration::from_secs(60),
        }
    }
}

type Reply<T = ()> = oneshot::Sender<Result<T, RunnerError>>;

pub(crate) enum Msg {
    Start(LaunchSpec, Reply),
    Stop(Reply),
    Reload(Reply),
    ChangeLayer(String, Reply),
    Shutdown { stop: bool, done: oneshot::Sender<()> },

    Exited { generation: u64, code: Option<i32> },
    Log { generation: u64, stream: LogStream, text: String },
    TcpUp { generation: u64, tx: mpsc::Sender<ClientMessage> },
    Tcp { generation: u64, incoming: Incoming },
    TcpDown { generation: u64 },
    RestartNow { generation: u64 },
    SystemdState { generation: u64, state: String },
    ReloadTimeout { id: u64 },
}

struct Shared {
    state: RunnerState,
    log: VecDeque<LogLine>,
}

/// Handle to the supervisor. Cheap to clone.
#[derive(Clone)]
pub struct Supervisor {
    tx: mpsc::Sender<Msg>,
    events: broadcast::Sender<RunnerEvent>,
    shared: Arc<Mutex<Shared>>,
}

fn lock(m: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Supervisor {
    /// Start the actor on `rt`.
    #[must_use]
    pub fn spawn(rt: &tokio::runtime::Handle, options: Options) -> Self {
        let (tx, rx) = mpsc::channel(256);
        let (events, _) = broadcast::channel(512);
        let shared = Arc::new(Mutex::new(Shared {
            state: RunnerState::default(),
            log: VecDeque::with_capacity(LOG_CAPACITY),
        }));
        let actor = Actor {
            rx,
            me: tx.clone(),
            events: events.clone(),
            shared: shared.clone(),
            options,
            generation: 0,
            spec: None,
            proc: Proc::None,
            tcp_task: None,
            tcp_tx: None,
            supports_reload_result: false,
            stop_requested: false,
            failures: Vec::new(),
            pending_reloads: VecDeque::new(),
            next_reload_id: 0,
        };
        rt.spawn(actor.run());
        Self { tx, events, shared }
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<RunnerEvent> {
        self.events.subscribe()
    }

    #[must_use]
    pub fn state(&self) -> RunnerState {
        lock(&self.shared).state.clone()
    }

    #[must_use]
    pub fn logs(&self) -> Vec<LogLine> {
        lock(&self.shared).log.iter().cloned().collect()
    }

    async fn call(&self, make: impl FnOnce(Reply) -> Msg) -> Result<(), RunnerError> {
        let (reply, rx) = oneshot::channel();
        self.tx.send(make(reply)).await.map_err(|_| RunnerError::Gone)?;
        rx.await.map_err(|_| RunnerError::Gone)?
    }

    /// Start kanata, replacing a running instance.
    ///
    /// # Errors
    /// Fails if the process cannot be spawned.
    pub async fn start(&self, spec: LaunchSpec) -> Result<(), RunnerError> {
        self.call(|r| Msg::Start(spec, r)).await
    }

    /// # Errors
    /// Only if the actor is gone.
    pub async fn stop(&self) -> Result<(), RunnerError> {
        self.call(Msg::Stop).await
    }

    /// Ask kanata to re-read its config and wait for the result.
    ///
    /// # Errors
    /// Not connected, rejected config, or no confirmation in time.
    pub async fn reload(&self) -> Result<(), RunnerError> {
        self.call(Msg::Reload).await
    }

    /// # Errors
    /// Not connected.
    pub async fn change_layer(&self, layer: String) -> Result<(), RunnerError> {
        self.call(|r| Msg::ChangeLayer(layer, r)).await
    }

    /// Stop the actor. With `stop_kanata` the process is stopped first;
    /// a systemd service is left running otherwise.
    pub async fn shutdown(&self, stop_kanata: bool) {
        let (done, rx) = oneshot::channel();
        if self.tx.send(Msg::Shutdown { stop: stop_kanata, done }).await.is_ok() {
            let _ = rx.await;
        }
    }
}

enum Proc {
    None,
    Child {
        kill: oneshot::Sender<()>,
        exited: oneshot::Receiver<()>,
    },
    Systemd { tasks: Vec<JoinHandle<()>> },
    External,
}

struct PendingReload {
    id: u64,
    reply: Reply,
    /// Kanata broadcast `ConfigFileReload` for it.
    confirmed: bool,
}

struct Actor {
    rx: mpsc::Receiver<Msg>,
    me: mpsc::Sender<Msg>,
    events: broadcast::Sender<RunnerEvent>,
    shared: Arc<Mutex<Shared>>,
    options: Options,

    generation: u64,
    spec: Option<LaunchSpec>,
    proc: Proc,
    tcp_task: Option<JoinHandle<()>>,
    tcp_tx: Option<mpsc::Sender<ClientMessage>>,
    /// Kanata ≥ 1.11 answers `Hello` and sends `ReloadResult`.
    supports_reload_result: bool,
    stop_requested: bool,
    failures: Vec<Instant>,
    pending_reloads: VecDeque<PendingReload>,
    next_reload_id: u64,
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

fn forward_lines(
    reader: impl AsyncRead + Unpin + Send + 'static,
    generation: u64,
    stream: LogStream,
    me: mpsc::Sender<Msg>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut lines = BufReader::new(reader).split(b'\n');
        while let Ok(Some(raw)) = lines.next_segment().await {
            let text = clean_line(&raw);
            if text.is_empty() {
                continue;
            }
            if me.send(Msg::Log { generation, stream, text }).await.is_err() {
                break;
            }
        }
    })
}

impl Actor {
    async fn run(mut self) {
        while let Some(msg) = self.rx.recv().await {
            if let Msg::Shutdown { stop, done } = msg {
                if stop {
                    self.stop_now().await;
                }
                self.drop_tcp();
                let _ = done.send(());
                return;
            }
            self.handle(msg).await;
        }
    }

    // ---- state publishing -------------------------------------------------

    fn update(&self, f: impl FnOnce(&mut RunnerState)) {
        let state = {
            let mut s = lock(&self.shared);
            f(&mut s.state);
            s.state.clone()
        };
        let _ = self.events.send(RunnerEvent::State { state });
    }

    fn set_status(&self, status: RunnerStatus) {
        self.update(|s| s.status = status);
    }

    fn log(&self, stream: LogStream, text: String) {
        let line = LogLine { ts_ms: now_ms(), stream, text };
        {
            let mut s = lock(&self.shared);
            if s.log.len() == LOG_CAPACITY {
                s.log.pop_front();
            }
            s.log.push_back(line.clone());
        }
        let _ = self.events.send(RunnerEvent::Log { line });
    }

    fn studio(&self, text: impl Into<String>) {
        self.log(LogStream::Studio, text.into());
    }

    fn last_output(&self, n: usize) -> String {
        let s = lock(&self.shared);
        let lines: Vec<&str> = s
            .log
            .iter()
            .rev()
            .filter(|l| l.stream != LogStream::Studio)
            .take(n)
            .map(|l| l.text.as_str())
            .collect();
        lines.into_iter().rev().collect::<Vec<_>>().join("\n")
    }

    // ---- message handling -------------------------------------------------

    #[allow(clippy::too_many_lines)]
    async fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Start(spec, reply) => {
                self.stop_now().await;
                self.stop_requested = false;
                self.failures.clear();
                self.update(|s| s.mode = spec.mode);
                self.spec = Some(spec);
                let _ = reply.send(self.launch().await);
            }
            Msg::Stop(reply) => {
                self.stop_requested = true;
                self.stop_now().await;
                let _ = reply.send(Ok(()));
            }
            Msg::Reload(reply) => self.reload(reply),
            Msg::ChangeLayer(layer, reply) => {
                let r = self.send_tcp(ClientMessage::ChangeLayer { new: layer });
                let _ = reply.send(r);
            }
            Msg::Shutdown { .. } => unreachable!("handled in run()"),

            Msg::Exited { generation, code } if generation == self.generation => {
                self.on_exit(code);
            }
            Msg::Log { generation, stream, text } if generation == self.generation => {
                self.log(stream, text);
            }
            Msg::TcpUp { generation, tx } if generation == self.generation => {
                self.tcp_tx = Some(tx);
                self.supports_reload_result = false;
                for m in [
                    ClientMessage::Hello {},
                    ClientMessage::RequestLayerNames {},
                    ClientMessage::RequestCurrentLayerName {},
                ] {
                    let _ = self.send_tcp(m);
                }
                let external = matches!(self.proc, Proc::External);
                self.update(|s| {
                    s.tcp_connected = true;
                    if external {
                        s.status = RunnerStatus::Running { pid: None };
                    }
                });
            }
            Msg::Tcp { generation, incoming } if generation == self.generation => {
                self.on_tcp(incoming);
            }
            Msg::TcpDown { generation } if generation == self.generation => {
                self.tcp_tx = None;
                self.fail_reloads(&RunnerError::NotConnected);
                let external = matches!(self.proc, Proc::External) && !self.stop_requested;
                self.update(|s| {
                    s.tcp_connected = false;
                    if external {
                        s.status = RunnerStatus::Starting;
                    }
                });
            }
            Msg::RestartNow { generation } if generation == self.generation => {
                if !self.stop_requested {
                    self.studio("restarting kanata");
                    let _ = self.launch().await;
                }
            }
            Msg::SystemdState { generation, state } if generation == self.generation => {
                self.on_systemd_state(&state);
            }
            Msg::ReloadTimeout { id } => {
                if let Some(pos) = self.pending_reloads.iter().position(|p| p.id == id) {
                    if let Some(p) = self.pending_reloads.remove(pos) {
                        let r = if p.confirmed { Ok(()) } else { Err(RunnerError::ReloadTimeout) };
                        let _ = p.reply.send(r);
                    }
                }
            }
            // Stale message from a previous generation.
            _ => {}
        }
    }

    async fn launch(&mut self) -> Result<(), RunnerError> {
        let Some(spec) = self.spec.clone() else {
            return Err(RunnerError::NotRunning);
        };
        self.generation += 1;
        let generation = self.generation;
        self.set_status(RunnerStatus::Starting);

        let result = match spec.mode {
            RunnerMode::ChildProcess => self.launch_child(&spec, generation),
            RunnerMode::SystemdUser => self.launch_systemd(&spec, generation).await,
            RunnerMode::External => {
                self.studio(format!("waiting for kanata on 127.0.0.1:{}", spec.port));
                self.proc = Proc::External;
                Ok(())
            }
        };

        match result {
            Ok(()) => {
                self.tcp_task = Some(tcp::spawn(spec.port, generation, self.me.clone()));
                Ok(())
            }
            Err(e) => {
                self.studio(e.to_string());
                self.set_status(RunnerStatus::Failed { message: e.to_string() });
                Err(e)
            }
        }
    }

    fn launch_child(&mut self, spec: &LaunchSpec, generation: u64) -> Result<(), RunnerError> {
        // Something already listening means a leftover kanata (or another
        // app) holds the port; a second kanata would fail to bind.
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], spec.port));
        if std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok() {
            return Err(RunnerError::Spawn(format!(
                "port {} is already in use, probably by a kanata that is still running. \
                 Stop it, choose another port, or use \"Attach to a kanata I start myself\"",
                spec.port
            )));
        }

        let mut cmd = hidden_command(&spec.kanata);
        crate::orphan::prepare(&mut cmd);
        cmd.args(spec.args())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        self.studio(format!("starting {} {}", spec.kanata.display(), spec.args().join(" ")));

        let mut child = cmd
            .spawn()
            .map_err(|e| RunnerError::Spawn(format!("cannot start {}: {e}", spec.kanata.display())))?;
        crate::orphan::adopt(&child);
        let pid = child.id();

        if let Some(out) = child.stdout.take() {
            forward_lines(out, generation, LogStream::Stdout, self.me.clone());
        }
        if let Some(err) = child.stderr.take() {
            forward_lines(err, generation, LogStream::Stderr, self.me.clone());
        }

        let (kill, kill_rx) = oneshot::channel::<()>();
        let (exited_tx, exited) = oneshot::channel::<()>();
        let me = self.me.clone();
        tokio::spawn(async move {
            let code = tokio::select! {
                status = child.wait() => status.ok().and_then(|s| s.code()),
                _ = kill_rx => {
                    let _ = child.kill().await;
                    None
                }
            };
            let _ = exited_tx.send(());
            let _ = me.send(Msg::Exited { generation, code }).await;
        });

        self.proc = Proc::Child { kill, exited };
        self.set_status(RunnerStatus::Running { pid });
        Ok(())
    }

    async fn launch_systemd(&mut self, spec: &LaunchSpec, generation: u64) -> Result<(), RunnerError> {
        if !cfg!(target_os = "linux") {
            return Err(RunnerError::Unsupported);
        }
        let mut tasks = Vec::new();
        // Follow the journal first so the startup lines are not missed.
        if let Ok(mut journal) = crate::systemd::follow_journal() {
            if let Some(out) = journal.stdout.take() {
                tasks.push(forward_lines(out, generation, LogStream::Stdout, self.me.clone()));
            }
            tasks.push(tokio::spawn(async move {
                let _ = journal.wait().await;
            }));
        }
        self.studio(format!("starting systemd user service {}", crate::systemd::UNIT));
        if let Err(e) = crate::systemd::start(spec).await {
            tasks.iter().for_each(JoinHandle::abort);
            return Err(RunnerError::Spawn(e));
        }
        let me = self.me.clone();
        tasks.push(tokio::spawn(async move {
            loop {
                tokio::time::sleep(SYSTEMD_POLL).await;
                let state = crate::systemd::active_state().await;
                if me.send(Msg::SystemdState { generation, state }).await.is_err() {
                    break;
                }
            }
        }));
        self.proc = Proc::Systemd { tasks };
        self.set_status(RunnerStatus::Running { pid: None });
        Ok(())
    }

    fn on_systemd_state(&self, state: &str) {
        let status = match state {
            "active" => RunnerStatus::Running { pid: None },
            "activating" | "reloading" => RunnerStatus::Starting,
            "failed" => RunnerStatus::Failed {
                message: format!("the systemd service failed. Last output:\n{}", self.last_output(5)),
            },
            _ => RunnerStatus::Stopped { reason: Some(format!("service is {state}")) },
        };
        let changed = lock(&self.shared).state.status != status;
        if changed {
            self.set_status(status);
        }
    }

    #[allow(clippy::single_match_else)] // both arms are substantial
    fn on_exit(&mut self, code: Option<i32>) {
        self.proc = Proc::None;
        self.drop_tcp();

        if self.stop_requested {
            self.set_status(RunnerStatus::Stopped { reason: None });
            return;
        }

        if code == Some(0) {
            // Kanata's emergency exit (LCtrl+Space+Esc) exits with 0. The user
            // wanted out, so do not bring it back.
            let reason = "kanata exited on its own (emergency exit or closed)".to_owned();
            self.studio(&reason);
            self.set_status(RunnerStatus::Stopped { reason: Some(reason) });
            return;
        }

        let now = Instant::now();
        let window = self.options.failure_window;
        self.failures.retain(|t| now.duration_since(*t) < window);
        self.failures.push(now);
        let attempt = self.failures.len();
        let code_text = code.map_or_else(|| "signal".to_owned(), |c| c.to_string());

        match self.options.backoff.get(attempt - 1).copied() {
            Some(delay) => {
                self.studio(format!("kanata exited ({code_text}), restarting in {} ms", delay.as_millis()));
                self.set_status(RunnerStatus::Restarting {
                    attempt: u32::try_from(attempt).unwrap_or(u32::MAX),
                    in_ms: u32::try_from(delay.as_millis()).unwrap_or(u32::MAX),
                });
                let me = self.me.clone();
                let generation = self.generation;
                tokio::spawn(async move {
                    tokio::time::sleep(delay).await;
                    let _ = me.send(Msg::RestartNow { generation }).await;
                });
            }
            None => {
                let message = format!(
                    "kanata keeps exiting (code {code_text}), gave up after {attempt} tries.\n{}",
                    self.last_output(5)
                );
                self.studio("giving up on restarts");
                self.set_status(RunnerStatus::Failed { message });
            }
        }
    }

    fn on_tcp(&mut self, incoming: Incoming) {
        match incoming {
            Incoming::CommandError(msg) => {
                self.studio(format!("kanata: {msg}"));
                if let Some(p) = self.pending_reloads.pop_front() {
                    let _ = p.reply.send(Err(RunnerError::ReloadFailed(msg)));
                }
            }
            Incoming::Message(m) => match m {
                ServerMessage::LayerChange { new } | ServerMessage::CurrentLayerName { name: new } => {
                    self.update(|s| s.active_layer = Some(new));
                }
                ServerMessage::LayerNames { names } => self.update(|s| s.layer_names = names),
                ServerMessage::HelloOk { version, protocol, .. } => {
                    self.supports_reload_result = true;
                    self.studio(format!("connected to kanata {version} (protocol {protocol})"));
                }
                ServerMessage::ConfigFileReload { .. } => {
                    self.studio("kanata reloaded the config");
                    let _ = self.send_tcp(ClientMessage::RequestLayerNames {});
                    if self.supports_reload_result {
                        if let Some(p) = self.pending_reloads.front_mut() {
                            p.confirmed = true;
                        }
                    } else if let Some(p) = self.pending_reloads.pop_front() {
                        // Older kanata: the broadcast is the only confirmation.
                        let _ = p.reply.send(Ok(()));
                    }
                }
                ServerMessage::ReloadResult { ok, .. } => {
                    if let Some(p) = self.pending_reloads.pop_front() {
                        let r = if ok {
                            Ok(())
                        } else {
                            Err(RunnerError::ReloadFailed(self.last_output(3)))
                        };
                        let _ = p.reply.send(r);
                    }
                }
                ServerMessage::Error { msg } => self.studio(format!("kanata: {msg}")),
                ServerMessage::HoldActivated { key } => {
                    let _ = self.events.send(RunnerEvent::TapHold { key, hold: true });
                }
                ServerMessage::TapActivated { key } => {
                    let _ = self.events.send(RunnerEvent::TapHold { key, hold: false });
                }
                _ => {}
            },
        }
    }

    fn send_tcp(&self, msg: ClientMessage) -> Result<(), RunnerError> {
        let tx = self.tcp_tx.as_ref().ok_or(RunnerError::NotConnected)?;
        tx.try_send(msg).map_err(|_| RunnerError::NotConnected)
    }

    fn reload(&mut self, reply: Reply) {
        let msg = ClientMessage::Reload {
            wait: Some(true),
            timeout_ms: Some(5000),
        };
        if let Err(e) = self.send_tcp(msg) {
            let _ = reply.send(Err(e));
            return;
        }
        self.next_reload_id += 1;
        let id = self.next_reload_id;
        self.pending_reloads.push_back(PendingReload { id, reply, confirmed: false });
        let me = self.me.clone();
        tokio::spawn(async move {
            tokio::time::sleep(RELOAD_TIMEOUT).await;
            let _ = me.send(Msg::ReloadTimeout { id }).await;
        });
    }

    fn fail_reloads(&mut self, e: &RunnerError) {
        for p in self.pending_reloads.drain(..) {
            let _ = p.reply.send(Err(e.clone()));
        }
    }

    fn drop_tcp(&mut self) {
        if let Some(t) = self.tcp_task.take() {
            t.abort();
        }
        self.tcp_tx = None;
        self.fail_reloads(&RunnerError::NotRunning);
        self.update(|s| {
            s.tcp_connected = false;
            s.active_layer = None;
        });
    }

    /// Stop whatever is running and wait until it is gone, so a following
    /// start never races the old process for the keyboard or the port.
    async fn stop_now(&mut self) {
        match std::mem::replace(&mut self.proc, Proc::None) {
            Proc::Child { kill, exited } => {
                let _ = kill.send(());
                if tokio::time::timeout(Duration::from_secs(3), exited).await.is_err() {
                    self.studio("kanata did not exit within 3 s");
                } else {
                    self.studio("kanata stopped");
                }
            }
            Proc::Systemd { tasks } => {
                tasks.iter().for_each(JoinHandle::abort);
                if let Err(e) = crate::systemd::stop().await {
                    self.studio(e);
                }
            }
            Proc::External | Proc::None => {}
        }
        // Invalidate pending restarts and stale tasks.
        self.generation += 1;
        self.drop_tcp();
        if self.stop_requested || self.spec.is_some() {
            self.set_status(RunnerStatus::Stopped { reason: None });
        }
    }
}
