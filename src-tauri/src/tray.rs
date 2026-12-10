//! System tray: status, start/stop, reload, layer switching.

use std::sync::Mutex;

use kanata_studio_runner::{RunnerState, RunnerStatus};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::AppState;

const ICON_RUNNING: &[u8] = include_bytes!("../icons/tray-running.png");
const ICON_STOPPED: &[u8] = include_bytes!("../icons/tray-stopped.png");

pub struct Tray {
    icon: TrayIcon,
    status: MenuItem<Wry>,
    toggle: MenuItem<Wry>,
    reload: MenuItem<Wry>,
    layers: Submenu<Wry>,
    /// Last rendered layer list and active layer, to avoid rebuilding menus.
    shown: Mutex<(Vec<String>, Option<String>, bool)>,
}

fn status_text(s: &RunnerState) -> String {
    let base = match &s.status {
        RunnerStatus::Stopped { .. } => "kanata stopped".to_owned(),
        RunnerStatus::Starting => "kanata starting…".to_owned(),
        RunnerStatus::Running { .. } => "kanata running".to_owned(),
        RunnerStatus::Restarting { attempt, .. } => format!("kanata restarting (try {attempt})"),
        RunnerStatus::Failed { .. } => "kanata failed, open for details".to_owned(),
    };
    match &s.active_layer {
        Some(layer) => format!("{base} · {layer}"),
        None => base,
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "kanata stopped", false, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle", "Start kanata", true, None::<&str>)?;
    let reload = MenuItem::with_id(app, "reload", "Reload config", false, None::<&str>)?;
    let layers = Submenu::with_id(app, "layers", "Layer", false)?;
    let open = MenuItem::with_id(app, "open", "Open Kanata Studio", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &toggle,
            &reload,
            &layers,
            &PredefinedMenuItem::separator(app)?,
            &open,
            &quit,
        ],
    )?;

    let icon = TrayIconBuilder::with_id("main")
        .icon(Image::from_bytes(ICON_STOPPED)?)
        .tooltip("Kanata Studio")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::show_main(tray.app_handle());
            }
        })
        .build(app)?;

    app.manage(Tray {
        icon,
        status,
        toggle,
        reload,
        layers,
        shown: Mutex::new((Vec::new(), None, false)),
    });
    Ok(())
}

fn on_menu(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref().to_owned();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let sup = app.state::<AppState>().supervisor.clone();
        match id.as_str() {
            "toggle" => {
                if sup.state().status.is_active() {
                    let _ = sup.stop().await;
                } else {
                    let _ = crate::commands::start(&app).await;
                }
            }
            "reload" => {
                let _ = sup.reload().await;
            }
            "open" => crate::show_main(&app),
            "quit" => crate::quit(&app).await,
            other => {
                if let Some(layer) = other.strip_prefix("layer:") {
                    let _ = sup.change_layer(layer.to_owned()).await;
                }
            }
        }
    });
}

/// Reflect the runner state in the tray. Cheap when nothing changed.
pub fn update(app: &AppHandle, s: &RunnerState) {
    let Some(tray) = app.try_state::<Tray>() else { return };
    let active = s.status.is_active();
    let _ = tray.status.set_text(status_text(s));
    let _ = tray.toggle.set_text(if active { "Stop kanata" } else { "Start kanata" });
    let _ = tray.reload.set_enabled(s.tcp_connected);
    let _ = tray.layers.set_enabled(s.tcp_connected && !s.layer_names.is_empty());
    let _ = tray.icon.set_tooltip(Some(format!("Kanata Studio · {}", status_text(s))));

    let mut shown = tray.shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let running_icon = matches!(s.status, RunnerStatus::Running { .. }) && s.tcp_connected;
    if shown.2 != running_icon {
        let bytes = if running_icon { ICON_RUNNING } else { ICON_STOPPED };
        if let Ok(img) = Image::from_bytes(bytes) {
            let _ = tray.icon.set_icon(Some(img));
        }
        shown.2 = running_icon;
    }

    if shown.0 != s.layer_names || shown.1 != s.active_layer {
        if let Ok(items) = tray.layers.items() {
            for item in &items {
                let _ = tray.layers.remove(item);
            }
        }
        for name in &s.layer_names {
            let checked = s.active_layer.as_deref() == Some(name.as_str());
            if let Ok(item) =
                CheckMenuItem::with_id(app, format!("layer:{name}"), name, true, checked, None::<&str>)
            {
                let item: &dyn IsMenuItem<Wry> = &item;
                let _ = tray.layers.append(item);
            }
        }
        shown.0.clone_from(&s.layer_names);
        shown.1.clone_from(&s.active_layer);
    }
}
