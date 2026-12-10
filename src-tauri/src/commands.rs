use std::collections::HashMap;

use kanata_studio_core::{apply, render, validate, EditError, Intent, Problem, Project};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::{storage, AppState};

/// Everything the UI needs after any change, in one round trip.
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
    #[error("{0}")]
    Io(String),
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

fn lock<'a>(state: &'a State<'_, AppState>) -> std::sync::MutexGuard<'a, Project> {
    // A poisoned lock only means a previous command panicked mid-edit; the
    // project itself is still a valid value, so keep going.
    state
        .project
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[tauri::command]
pub fn get_snapshot(state: State<'_, AppState>) -> Snapshot {
    snapshot(&lock(&state))
}

/// Apply an edit atomically. On error the project is left unchanged.
#[tauri::command]
pub fn apply_intent(state: State<'_, AppState>, intent: Intent) -> Result<Snapshot, CommandError> {
    let mut guard = lock(&state);
    let mut next = guard.clone();
    apply(&mut next, intent)?;
    *guard = next;
    Ok(snapshot(&guard))
}

#[tauri::command]
pub fn reset_project(state: State<'_, AppState>) -> Snapshot {
    let mut guard = lock(&state);
    *guard = Project::starter();
    snapshot(&guard)
}

/// Persist the project and write the generated `.kbd` next to it.
/// Refuses to write a config kanata would reject.
#[tauri::command]
pub fn save_project(app: AppHandle, state: State<'_, AppState>) -> Result<String, CommandError> {
    let project = lock(&state).clone();
    let snap = snapshot(&project);
    if let Some(p) = snap.problem {
        return Err(CommandError::Io(format!("not saved, config is invalid: {}", p.message)));
    }
    storage::save(&app, &project, &snap.kbd)
        .map(|path| path.display().to_string())
        .map_err(|e| CommandError::Io(e.to_string()))
}
