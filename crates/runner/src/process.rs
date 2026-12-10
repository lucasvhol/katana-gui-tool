//! Spawning kanata (and other helper commands) without console windows.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A `Command` that never opens a console window on Windows.
pub fn hidden_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Find a kanata binary: the explicit path if it exists, otherwise `PATH`.
///
/// The Windows `kanata_gui` builds are skipped because they run their own
/// tray icon and would compete with this app.
#[must_use]
pub fn find_kanata(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        return p.is_file().then(|| p.to_path_buf());
    }
    if let Ok(p) = which::which("kanata") {
        return Some(p);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| {
            let name = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            name.starts_with("kanata")
                && !name.contains("gui")
                && !name.contains("studio")
                && p.is_file()
                && (cfg!(not(windows)) || p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")))
        })
}

/// Run `kanata --version` and return e.g. `"1.11.0"`.
///
/// # Errors
/// Returns a message if the binary cannot be run or prints nothing usable.
pub async fn kanata_version(kanata: &Path) -> Result<String, String> {
    let out = tokio::time::timeout(
        Duration::from_secs(5),
        hidden_command(kanata).arg("--version").output(),
    )
    .await
    .map_err(|_| "timed out running --version".to_owned())?
    .map_err(|e| e.to_string())?;

    let text = String::from_utf8_lossy(&out.stdout);
    parse_version(&text).ok_or_else(|| format!("unexpected --version output: {}", text.trim()))
}

fn parse_version(text: &str) -> Option<String> {
    text.split_whitespace()
        .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()) && w.contains('.'))
        .map(str::to_owned)
}

/// Clean a log line from kanata: strip ANSI colours and trailing whitespace.
#[must_use]
pub fn clean_line(raw: &[u8]) -> String {
    String::from_utf8_lossy(&strip_ansi_escapes::strip(raw))
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parsing() {
        assert_eq!(parse_version("kanata 1.11.0\n").as_deref(), Some("1.11.0"));
        assert_eq!(parse_version("garbage"), None);
    }

    #[test]
    fn ansi_is_stripped() {
        assert_eq!(clean_line(b"\x1b[32mINFO\x1b[0m hello  \n"), "INFO hello");
    }
}
