use crate::controller::Controller;
use crate::rest;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::{fs, io};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Animations {
    On,
    Reduced,
    Off,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub stroke_color: String,
    pub stroke_width: f64,
    pub font_size: f64,
    pub duration_ms: u64,
    pub rest_enabled: bool,
    pub rest_port: u16,
    pub allow_external_clear_all: bool,
    pub animations: Animations,
    pub max_fps: u32,
    pub shortcut_draw: String,
    pub shortcut_toggle: String,
    pub shortcut_clear: String,
    pub shortcut_pause: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            stroke_color: "#ff4444".into(),
            stroke_width: 3.0,
            font_size: 16.0,
            duration_ms: 5000,
            rest_enabled: false,
            rest_port: 37291,
            allow_external_clear_all: false,
            animations: Animations::On,
            max_fps: 60,
            shortcut_draw: "CmdOrCtrl+Alt+Shift+D".into(),
            shortcut_toggle: "CmdOrCtrl+Alt+Shift+H".into(),
            shortcut_clear: "CmdOrCtrl+Alt+Shift+C".into(),
            shortcut_pause: "CmdOrCtrl+Alt+Shift+P".into(),
        }
    }
}

type Action = fn(&Controller);

pub struct Store {
    settings: Mutex<Settings>,
    problems: Mutex<Vec<String>>,
}

impl Store {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings: Mutex::new(settings),
            problems: Mutex::default(),
        }
    }

    pub fn get(&self) -> Settings {
        self.settings.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn report(&self, problem: String) {
        eprintln!("{problem}");
        self.problems.lock().unwrap_or_else(|e| e.into_inner()).push(problem);
    }
}

#[derive(Serialize)]
pub struct SettingsView {
    settings: Settings,
    start_at_login: bool,
    problems: Vec<String>,
}

fn file(name: &str) -> PathBuf {
    overlay_ipc::data_dir().join(name)
}

fn write(name: &str, content: &str) -> io::Result<()> {
    let path = file(name);
    fs::create_dir_all(overlay_ipc::data_dir())?;
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600))?;
    }
    fs::rename(temporary, path)
}

pub fn load() -> Settings {
    let Ok(text) = fs::read_to_string(file("settings.json")) else {
        return Settings::default();
    };
    let parsed = serde_json::from_str::<Settings>(&text)
        .map_err(|e| e.to_string())
        .and_then(|s| check(&s).map(|_| s));
    parsed.unwrap_or_else(|e| {
        eprintln!("settings.json is invalid, using defaults: {e}");
        let _ = fs::rename(file("settings.json"), file("settings.bad.json"));
        Settings::default()
    })
}

fn check(s: &Settings) -> Result<(), String> {
    let mut probe = overlay_core::parse_spec(serde_json::json!({
        "type": "toast",
        "text": "x",
        "duration_ms": s.duration_ms,
        "style": { "stroke_color": s.stroke_color, "stroke_width": s.stroke_width, "font_size": s.font_size }
    }))
    .map_err(|e| e.to_string())?;
    overlay_core::validate::spec(&mut probe).map_err(|e| e.to_string())?;
    if s.rest_port < 1024 {
        return Err("the REST port must be 1024 or higher".into());
    }
    if !(10..=240).contains(&s.max_fps) {
        return Err("the frame rate must be between 10 and 240".into());
    }
    for key in [&s.shortcut_draw, &s.shortcut_toggle, &s.shortcut_clear, &s.shortcut_pause] {
        key.parse::<Shortcut>().map_err(|e| format!("shortcut '{key}': {e}"))?;
    }
    Ok(())
}

pub fn view(app: &AppHandle) -> SettingsView {
    let store = app.state::<Store>();
    SettingsView {
        settings: store.get(),
        start_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        problems: store.problems.lock().unwrap_or_else(|e| e.into_inner()).clone(),
    }
}

pub async fn apply(app: &AppHandle, settings: Settings, start_at_login: bool) -> Result<(), String> {
    check(&settings)?;
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    write("settings.json", &text).map_err(|e| e.to_string())?;
    let store = app.state::<Store>();
    *store.settings.lock().unwrap_or_else(|e| e.into_inner()) = settings.clone();
    store.problems.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let login = app.autolaunch();
    if login.is_enabled().unwrap_or(false) != start_at_login {
        let changed = if start_at_login { login.enable() } else { login.disable() };
        if let Err(e) = changed {
            store.report(format!("Start at login could not be changed: {e}"));
        }
    }
    app.state::<Controller>().settings(settings).await;
    register_shortcuts(app);
    rest::restart(app).await;
    Ok(())
}

pub fn register_shortcuts(app: &AppHandle) {
    let store = app.state::<Store>();
    let s = store.get();
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();
    let actions: [(&str, Action); 4] = [
        (&s.shortcut_draw, Controller::toggle_drawing),
        (&s.shortcut_toggle, Controller::toggle_visible),
        (&s.shortcut_clear, Controller::clear_all),
        (&s.shortcut_pause, Controller::toggle_paused),
    ];
    for (key, action) in actions {
        let registered = manager.on_shortcut(key, move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                action(&app.state::<Controller>());
            }
        });
        if let Err(e) = registered {
            store.report(format!("Shortcut {key} is not available: {e}"));
        }
    }
}

pub fn token() -> io::Result<String> {
    match fs::read_to_string(file("token")) {
        Ok(t) if t.trim().len() == 64 => Ok(t.trim().into()),
        _ => new_token(),
    }
}

pub fn new_token() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    write("token", &token)?;
    Ok(token)
}
