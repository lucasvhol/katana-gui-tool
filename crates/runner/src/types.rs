//! Public, serializable types shared with the UI.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// How kanata is run. See the README for the trade-offs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum RunnerMode {
    /// Spawn kanata as a hidden child process (default on every OS).
    #[default]
    ChildProcess,
    /// Linux: run kanata as a systemd user service that outlives the GUI.
    SystemdUser,
    /// Kanata is started by something else; only attach over TCP.
    External,
}

/// Everything needed to start kanata once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub mode: RunnerMode,
    pub kanata: PathBuf,
    pub cfg: PathBuf,
    pub port: u16,
    pub extra_args: Vec<String>,
}

impl LaunchSpec {
    /// Command-line arguments passed to kanata.
    ///
    /// `--no-wait` matters: without it kanata blocks on "Press enter to exit"
    /// after an error, which would hang a hidden process forever.
    #[must_use]
    pub fn args(&self) -> Vec<String> {
        let mut a = vec![
            "--cfg".to_owned(),
            self.cfg.display().to_string(),
            "--port".to_owned(),
            format!("127.0.0.1:{}", self.port),
            "--nodelay".to_owned(),
            "--no-wait".to_owned(),
            "--log-layer-changes".to_owned(),
        ];
        a.extend(self.extra_args.iter().cloned());
        a
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum RunnerStatus {
    Stopped {
        /// Why it stopped, when it was not requested from the GUI.
        reason: Option<String>,
    },
    Starting,
    Running {
        pid: Option<u32>,
    },
    Restarting {
        attempt: u32,
        #[serde(rename = "inMs")]
        in_ms: u32,
    },
    Failed {
        message: String,
    },
}

impl RunnerStatus {
    #[must_use]
    pub const fn is_active(&self) -> bool {
        matches!(self, Self::Starting | Self::Running { .. } | Self::Restarting { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum LogStream {
    Stdout,
    Stderr,
    /// Messages from Kanata Studio itself.
    Studio,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    /// Unix time in milliseconds. `f64` because JS numbers are doubles.
    pub ts_ms: f64,
    pub stream: LogStream,
    pub text: String,
}

/// Snapshot of the runner for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RunnerState {
    pub mode: RunnerMode,
    pub status: RunnerStatus,
    pub tcp_connected: bool,
    pub active_layer: Option<String>,
    pub layer_names: Vec<String>,
}

impl Default for RunnerState {
    fn default() -> Self {
        Self {
            mode: RunnerMode::default(),
            status: RunnerStatus::Stopped { reason: None },
            tcp_connected: false,
            active_layer: None,
            layer_names: Vec::new(),
        }
    }
}

/// Pushed to the UI as things happen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RunnerEvent {
    State { state: RunnerState },
    Log { line: LogLine },
    /// A tap-hold key resolved. Lets the UI show tap vs hold live.
    TapHold { key: String, hold: bool },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "kind", content = "detail", rename_all = "kebab-case")]
pub enum RunnerError {
    #[error("kanata is not running")]
    NotRunning,
    #[error("not connected to kanata's TCP server")]
    NotConnected,
    #[error("kanata rejected the config: {0}")]
    ReloadFailed(String),
    #[error("kanata did not confirm the reload in time")]
    ReloadTimeout,
    #[error("{0}")]
    Spawn(String),
    #[error("this mode is not supported on this OS")]
    Unsupported,
    #[error("the runner has shut down")]
    Gone,
}
