#![cfg_attr(windows, windows_subsystem = "windows")]

mod controller;
mod overlay;
mod platform;
mod rest;
mod server;
mod settings;
mod tray;

use controller::{Controller, Snapshot};
use settings::{Settings, SettingsView};
use tauri::{AppHandle, Manager, RunEvent, State, WebviewWindow};

#[tauri::command]
async fn snapshot(window: WebviewWindow, controller: State<'_, Controller>) -> Result<Option<Snapshot>, ()> {
    Ok(controller.snapshot(overlay::display_of(window.label())).await)
}

#[tauri::command]
async fn rendered(window: WebviewWindow, controller: State<'_, Controller>, revision: u64) -> Result<(), ()> {
    controller.rendered(overlay::display_of(window.label()), revision).await;
    Ok(())
}

#[tauri::command]
async fn draw_create(window: WebviewWindow, controller: State<'_, Controller>, annotation: serde_json::Value) -> Result<(), String> {
    controller
        .draw_create(overlay::display_of(window.label()), annotation)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn draw_undo(controller: State<'_, Controller>) -> Result<(), ()> {
    controller.draw_undo();
    Ok(())
}

#[tauri::command]
async fn draw_exit(controller: State<'_, Controller>) -> Result<(), ()> {
    controller.set_drawing(false);
    Ok(())
}

#[tauri::command]
async fn get_settings(app: AppHandle) -> SettingsView {
    settings::view(&app)
}

#[tauri::command]
async fn save_settings(app: AppHandle, settings: Settings, start_at_login: bool) -> Result<SettingsView, String> {
    settings::apply(&app, settings, start_at_login).await?;
    Ok(settings::view(&app))
}

#[tauri::command]
async fn get_token() -> Result<String, String> {
    settings::token().map_err(|e| e.to_string())
}

#[tauri::command]
async fn regenerate_token(app: AppHandle) -> Result<String, String> {
    let token = settings::new_token().map_err(|e| e.to_string())?;
    rest::restart(&app).await;
    Ok(token)
}

fn main() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| tray::open_settings(app.clone())))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build());
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_nspanel::init());

    let app = builder
        .invoke_handler(tauri::generate_handler![
            snapshot,
            rendered,
            draw_create,
            draw_undo,
            draw_exit,
            get_settings,
            save_settings,
            get_token,
            regenerate_token
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle().clone();
            let settings = settings::load();
            settings::token()?;
            let topology = overlay::read_topology(&handle)?;
            app.manage(settings::Store::new(settings.clone()));
            app.manage(rest::Server::default());
            tray::create(&handle)?;
            app.manage(Controller::start(handle.clone(), topology.clone(), settings));
            overlay::sync(&handle, &topology)?;
            settings::register_shortcuts(&handle);
            platform::watch_displays(handle.clone());
            tauri::async_runtime::spawn(async move {
                rest::restart(&handle).await;
                server::run(handle).await;
            });
            Ok(())
        })
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(|_, event| {
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        }),
        Err(e) => {
            eprintln!("OverlayKit could not start: {e}");
            std::process::exit(1);
        }
    }
}
