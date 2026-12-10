use std::collections::HashMap;
use std::path::PathBuf;

use kanata_studio_core::{apply, render, validate, EditError, Intent, Problem, Project};
use kanata_studio_runner::{
    find_kanata, kanata_version, LaunchSpec, LogLine, RunnerError, RunnerState,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::settings::Settings;
use crate::{storage, AppState};

/// Everything the editor needs after any change, in one round trip.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub project: Project,
    /// Rendered `.kbd` text.
    pub kbd: String,
    /// First problem reported by kanata's parser, if any.
    pub problem: Option<Problem>,
}

#[derive(Debug, thiserror::Error, Serialize, specta::Type)]
#[serde(tag = "kind", content = "detail", rename_all = "kebab-case")]
pub enum CommandError {
    #[error(transparent)]
    Edit(#[from] EditError),
    #[error(transparent)]
    Runner(#[from] RunnerError),
    #[error("{0}")]
    Io(String),
    #[error("kanata was not found. Set its path in Settings or add it to PATH")]
    KanataNotFound,
    #[error("the config is invalid: {0}")]
    InvalidConfig(String),
}

impl From<std::io::Error> for CommandError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

fn snapshot(project: &Project) -> Snapshot {
    let kbd = render(project);
    let problem = validate(&kbd, HashMap::new()).err();
    Snapshot {
        project: project.clone(),
        kbd,
        problem,
    }
}

fn lock<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // A poisoned lock only means an earlier command panicked mid-edit; the
    // value itself is still valid, so keep going.
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

// ---- editor ----------------------------------------------------------------

#[tauri::command]
pub fn get_snapshot(state: State<'_, AppState>) -> Snapshot {
    snapshot(&lock(&state.project))
}

/// Apply an edit atomically. On error the project is left unchanged.
#[tauri::command]
pub fn apply_intent(state: State<'_, AppState>, intent: Intent) -> Result<Snapshot, CommandError> {
    let mut guard = lock(&state.project);
    let mut next = guard.clone();
    apply(&mut next, intent)?;
    *guard = next;
    Ok(snapshot(&guard))
}

#[tauri::command]
pub fn reset_project(state: State<'_, AppState>) -> Snapshot {
    let mut guard = lock(&state.project);
    *guard = Project::starter();
    snapshot(&guard)
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ReloadOutcome {
    /// Kanata is not running, nothing to reload.
    NotRunning,
    Reloaded,
    Failed { message: String },
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveOutcome {
    pub path: String,
    pub reload: ReloadOutcome,
}

/// Write project + `.kbd` without reloading. Refuses invalid configs.
pub(crate) fn write_config(app: &AppHandle) -> Result<PathBuf, CommandError> {
    let state = app.state::<AppState>();
    let project = lock(&state.project).clone();
    let snap = snapshot(&project);
    if let Some(p) = snap.problem {
        return Err(CommandError::InvalidConfig(p.message));
    }
    Ok(storage::save(app, &project, &snap.kbd)?)
}

/// Persist the project, write the generated `.kbd` and, if kanata is
/// running, make it reload so the change applies immediately.
#[tauri::command]
pub async fn save_project(app: AppHandle) -> Result<SaveOutcome, CommandError> {
    let path = write_config(&app)?;
    let supervisor = app.state::<AppState>().supervisor.clone();
    let reload = if supervisor.state().tcp_connected {
        match supervisor.reload().await {
            Ok(()) => ReloadOutcome::Reloaded,
            Err(e) => ReloadOutcome::Failed { message: e.to_string() },
        }
    } else {
        ReloadOutcome::NotRunning
    };
    Ok(SaveOutcome {
        path: path.display().to_string(),
        reload,
    })
}

// ---- runner ----------------------------------------------------------------

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RunnerSnapshot {
    pub state: RunnerState,
    pub logs: Vec<LogLine>,
}

#[tauri::command]
pub fn get_runner(state: State<'_, AppState>) -> RunnerSnapshot {
    RunnerSnapshot {
        state: state.supervisor.state(),
        logs: state.supervisor.logs(),
    }
}

pub(crate) fn launch_spec(app: &AppHandle, settings: &Settings) -> Result<LaunchSpec, CommandError> {
    let explicit = settings.kanata_path.as_deref().map(PathBuf::from);
    let kanata = find_kanata(explicit.as_deref()).ok_or(CommandError::KanataNotFound)?;
    let cfg = storage::kbd_path(app)?;
    if !cfg.exists() {
        // First run: kanata needs a file to start with.
        write_config(app)?;
    }
    Ok(LaunchSpec {
        mode: settings.mode,
        kanata,
        cfg,
        port: settings.port,
        extra_args: settings.extra_args.clone(),
    })
}

pub(crate) async fn start(app: &AppHandle) -> Result<(), CommandError> {
    let state = app.state::<AppState>();
    let settings = lock(&state.settings).clone();
    let spec = launch_spec(app, &settings)?;
    Ok(state.supervisor.start(spec).await?)
}

#[tauri::command]
pub async fn start_kanata(app: AppHandle) -> Result<(), CommandError> {
    start(&app).await
}

#[tauri::command]
pub async fn stop_kanata(state: State<'_, AppState>) -> Result<(), CommandError> {
    Ok(state.supervisor.stop().await?)
}

#[tauri::command]
pub async fn reload_kanata(state: State<'_, AppState>) -> Result<(), CommandError> {
    Ok(state.supervisor.reload().await?)
}

#[tauri::command]
pub async fn change_kanata_layer(state: State<'_, AppState>, layer: String) -> Result<(), CommandError> {
    Ok(state.supervisor.change_layer(layer).await?)
}

// ---- settings --------------------------------------------------------------

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    lock(&state.settings).clone()
}

/// Save settings. Restarts kanata if a launch option changed while running.
#[tauri::command]
pub async fn set_settings(app: AppHandle, settings: Settings) -> Result<Settings, CommandError> {
    let state = app.state::<AppState>();
    let previous = std::mem::replace(&mut *lock(&state.settings), settings.clone());
    storage::save_settings(&app, &settings)?;

    if settings.launch_at_login != previous.launch_at_login {
        crate::autostart(&app, settings.launch_at_login);
    }
    if settings.launch_differs(&previous) && state.supervisor.state().status.is_active() {
        start(&app).await?;
    }
    Ok(settings)
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct KanataInfo {
    pub path: Option<String>,
    pub version: Option<String>,
    pub error: Option<String>,
}

/// Locate kanata (explicit path or `PATH`) and read its version.
#[tauri::command]
pub async fn detect_kanata(path: Option<String>) -> KanataInfo {
    let explicit = path.filter(|p| !p.trim().is_empty()).map(PathBuf::from);
    let Some(found) = find_kanata(explicit.as_deref()) else {
        return KanataInfo {
            path: None,
            version: None,
            error: Some(if explicit.is_some() {
                "file not found".into()
            } else {
                "kanata is not on PATH".into()
            }),
        };
    };
    let (version, error) = match kanata_version(&found).await {
        Ok(v) => (Some(v), None),
        Err(e) => (None, Some(e)),
    };
    KanataInfo {
        path: Some(found.display().to_string()),
        version,
        error,
    }
}
