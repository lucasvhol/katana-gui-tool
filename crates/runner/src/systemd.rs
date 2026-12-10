//! Linux: kanata as a systemd *user* service, so remapping keeps working when
//! the GUI is closed and starts at login without the GUI.

use std::path::PathBuf;
use std::process::Stdio;

use tokio::process::Child;

use crate::process::hidden_command;
use crate::types::LaunchSpec;

pub const UNIT: &str = "kanata-studio.service";

/// Quote one `ExecStart` argument for systemd.
fn quote(arg: &str) -> String {
    let escaped = arg.replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%");
    format!("\"{escaped}\"")
}

/// The unit file content for `spec`.
#[must_use]
pub fn unit_file(spec: &LaunchSpec) -> String {
    let exec: Vec<String> = std::iter::once(spec.kanata.display().to_string())
        .chain(spec.args())
        .map(|a| quote(&a))
        .collect();
    format!(
        "# Managed by Kanata Studio. Changes are overwritten.\n\
         [Unit]\n\
         Description=kanata keyboard remapper (Kanata Studio)\n\
         StartLimitIntervalSec=60\n\
         StartLimitBurst=3\n\
         \n\
         [Service]\n\
         Type=simple\n\
         ExecStart={}\n\
         Restart=on-failure\n\
         RestartSec=2\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        exec.join(" ")
    )
}

fn unit_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("systemd/user").join(UNIT))
}

async fn systemctl(args: &[&str]) -> Result<String, String> {
    let out = hidden_command("systemctl")
        .arg("--user")
        .args(args)
        .output()
        .await
        .map_err(|e| format!("systemctl: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!(
            "systemctl --user {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Write the unit and (re)start it.
pub async fn start(spec: &LaunchSpec) -> Result<(), String> {
    let path = unit_path().ok_or("cannot find the user config directory")?;
    if let Some(dir) = path.parent() {
        tokio::fs::create_dir_all(dir).await.map_err(|e| e.to_string())?;
    }
    tokio::fs::write(&path, unit_file(spec)).await.map_err(|e| e.to_string())?;
    systemctl(&["daemon-reload"]).await?;
    systemctl(&["reset-failed", UNIT]).await.ok();
    systemctl(&["restart", UNIT]).await.map(drop)
}

pub async fn stop() -> Result<(), String> {
    systemctl(&["stop", UNIT]).await.map(drop)
}

/// `active`, `activating`, `failed`, `inactive`, ...
pub async fn active_state() -> String {
    match systemctl(&["is-active", UNIT]).await {
        Ok(s) | Err(s) => s.lines().next().unwrap_or("unknown").to_owned(),
    }
}

/// Follow the service's journal from now on.
pub fn follow_journal() -> std::io::Result<Child> {
    hidden_command("journalctl")
        .args(["--user", "--unit", UNIT, "--follow", "--lines=0", "--output=cat"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_quotes_paths_with_spaces_and_percent() {
        let spec = LaunchSpec {
            mode: crate::RunnerMode::SystemdUser,
            kanata: "/opt/my tools/kanata".into(),
            cfg: "/home/u/100%/a.kbd".into(),
            port: 4039,
            extra_args: vec![],
        };
        let unit = unit_file(&spec);
        assert!(unit.contains(r#"ExecStart="/opt/my tools/kanata" "--cfg" "/home/u/100%%/a.kbd""#), "{unit}");
        assert!(unit.contains(r#""--no-wait""#));
        assert!(unit.contains("Restart=on-failure"));
    }
}
