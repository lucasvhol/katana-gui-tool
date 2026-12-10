//! Persistence in the OS app-config directory.
//! Writes are atomic (temp file + rename) so kanata never reads a half file.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use kanata_studio_core::Project;
use tauri::{AppHandle, Manager};

use crate::settings::Settings;

const PROJECT_FILE: &str = "project.json";
const SETTINGS_FILE: &str = "settings.json";
pub const GENERATED_KBD: &str = "studio.generated.kbd";

pub fn dir(app: &AppHandle) -> io::Result<PathBuf> {
    let d = app
        .path()
        .app_config_dir()
        .map_err(|e| io::Error::other(e.to_string()))?;
    fs::create_dir_all(&d)?;
    Ok(d)
}

/// The config file kanata is started with.
pub fn kbd_path(app: &AppHandle) -> io::Result<PathBuf> {
    Ok(dir(app)?.join(GENERATED_KBD))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(tmp, path)
}

pub fn load(app: &AppHandle) -> io::Result<Project> {
    let text = fs::read_to_string(dir(app)?.join(PROJECT_FILE))?;
    serde_json::from_str(&text).map_err(io::Error::other)
}

/// Returns the path of the written `.kbd`.
pub fn save(app: &AppHandle, project: &Project, kbd: &str) -> io::Result<PathBuf> {
    let d = dir(app)?;
    let json = serde_json::to_vec_pretty(project).map_err(io::Error::other)?;
    write_atomic(&d.join(PROJECT_FILE), &json)?;
    let kbd_path = d.join(GENERATED_KBD);
    write_atomic(&kbd_path, kbd.as_bytes())?;
    Ok(kbd_path)
}

pub fn load_settings(app: &AppHandle) -> Settings {
    dir(app)
        .and_then(|d| fs::read_to_string(d.join(SETTINGS_FILE)))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_settings(app: &AppHandle, settings: &Settings) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(settings).map_err(io::Error::other)?;
    write_atomic(&dir(app)?.join(SETTINGS_FILE), &json)
}
