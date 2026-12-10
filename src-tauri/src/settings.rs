use kanata_studio_runner::RunnerMode;
use serde::{Deserialize, Serialize};

/// User settings, stored as `settings.json` next to the project.
/// Unknown or missing fields fall back to defaults, so old files keep loading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Explicit kanata binary. `None` searches `PATH`.
    pub kanata_path: Option<String>,
    pub mode: RunnerMode,
    /// TCP port for kanata's server (4039 is what OverKeys and others expect).
    pub port: u16,
    /// Extra kanata flags, e.g. `--debug`.
    pub extra_args: Vec<String>,
    /// Start kanata when the app starts.
    pub start_on_launch: bool,
    /// Start the app (minimised to the tray) at login.
    pub launch_at_login: bool,
    /// Closing the window hides it to the tray instead of quitting.
    pub close_to_tray: bool,
    /// Switch the editor to the layer kanata reports as active.
    pub follow_active_layer: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            kanata_path: None,
            mode: RunnerMode::ChildProcess,
            port: 4039,
            extra_args: Vec::new(),
            start_on_launch: true,
            launch_at_login: false,
            close_to_tray: true,
            follow_active_layer: true,
        }
    }
}

impl Settings {
    /// Fields that require restarting kanata when they change.
    #[must_use]
    pub fn launch_differs(&self, other: &Self) -> bool {
        self.kanata_path != other.kanata_path
            || self.mode != other.mode
            || self.port != other.port
            || self.extra_args != other.extra_args
    }
}
