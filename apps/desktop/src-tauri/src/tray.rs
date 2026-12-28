use crate::controller::Controller;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, Wry};

struct Items {
    state: MenuItem<Wry>,
    clients: MenuItem<Wry>,
    draw: MenuItem<Wry>,
    show: MenuItem<Wry>,
    hide: MenuItem<Wry>,
    pause: MenuItem<Wry>,
    resume: MenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, text: &str, enabled| MenuItem::with_id(app, id, text, enabled, None::<&str>);
    let line = || PredefinedMenuItem::separator(app);
    let items = Items {
        state: item("state", "Overlay: Enabled", false)?,
        clients: item("clients", "Connected clients: 0", false)?,
        draw: item("draw", "Draw on screen", true)?,
        show: item("show", "Show annotations", false)?,
        hide: item("hide", "Hide annotations", true)?,
        pause: item("pause", "Pause external commands", true)?,
        resume: item("resume", "Resume external commands", false)?,
    };
    let menu = Menu::with_items(
        app,
        &[
            &item("title", "OverlayKit", false)?,
            &line()?,
            &items.state,
            &items.clients,
            &line()?,
            &items.draw,
            &items.show,
            &items.hide,
            &item("clear", "Clear all annotations", true)?,
            &items.pause,
            &items.resume,
            &line()?,
            &item("settings", "Settings", true)?,
            &item("quit", "Quit", true)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id("main").tooltip("OverlayKit").menu(&menu).on_menu_event(|app, event| {
        let controller = app.state::<Controller>();
        match event.id().as_ref() {
            "draw" => controller.toggle_drawing(),
            "show" => controller.set_visible(true),
            "hide" => controller.set_visible(false),
            "clear" => controller.clear_all(),
            "pause" => controller.set_paused(true),
            "resume" => controller.set_paused(false),
            "settings" => open_settings(app.clone()),
            "quit" => app.exit(0),
            _ => {}
        }
    });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    app.manage(items);
    Ok(())
}

pub fn refresh(app: &AppHandle, clients: usize, paused: bool, visible: bool, drawing: bool) {
    let items = app.state::<Items>();
    let state = match (paused, visible) {
        (true, _) => "Overlay: Paused",
        (false, false) => "Overlay: Hidden",
        (false, true) => "Overlay: Enabled",
    };
    let _ = items.state.set_text(state);
    let _ = items.clients.set_text(format!("Connected clients: {clients}"));
    let _ = items.draw.set_text(if drawing { "Stop drawing" } else { "Draw on screen" });
    let _ = items.show.set_enabled(!visible);
    let _ = items.hide.set_enabled(visible);
    let _ = items.pause.set_enabled(!paused);
    let _ = items.resume.set_enabled(paused);
}

pub fn open_settings(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Some(window) = app.get_webview_window("settings") {
            let _ = window.set_focus();
            return;
        }
        let built = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("settings.html".into()))
            .title("OverlayKit Settings")
            .inner_size(520.0, 720.0)
            .build();
        if let Err(e) = built {
            eprintln!("could not open settings: {e}");
        }
    });
}
