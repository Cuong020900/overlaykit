use crate::controller::Controller;
use crate::platform;
use overlay_core::{Display, GlobalUnit, Point, Size, Topology};
use std::collections::HashSet;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const PREFIX: &str = "overlay-";

pub fn label(display: &str) -> String {
    format!("{PREFIX}{display}")
}

pub fn display_of(label: &str) -> &str {
    label.strip_prefix(PREFIX).unwrap_or(label)
}

pub fn read_topology(app: &AppHandle) -> tauri::Result<Topology> {
    let monitors = app.available_monitors()?;
    let primary = app.primary_monitor()?;
    let points = cfg!(target_os = "macos");
    let mut used = HashSet::new();
    let mut displays: Vec<Display> = monitors
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let name = m.name().cloned().unwrap_or_else(|| format!("Display {}", i + 1));
            let slug: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase();
            let mut id = if slug.is_empty() { format!("display{}", i + 1) } else { slug };
            if !used.insert(id.clone()) {
                id = format!("{id}-{}", i + 1);
                used.insert(id.clone());
            }
            let scale = m.scale_factor();
            let unit = if points { scale } else { 1.0 };
            let (p, s) = (m.position(), m.size());
            Display {
                id,
                name: name.trim_start_matches(r"\\.\").into(),
                primary: primary.as_ref().is_some_and(|x| x.position() == p && x.name() == m.name()),
                position: Point {
                    x: p.x as f64 / unit,
                    y: p.y as f64 / unit,
                },
                logical_size: Size {
                    width: s.width as f64 / scale,
                    height: s.height as f64 / scale,
                },
                physical_size: Size {
                    width: s.width as f64,
                    height: s.height as f64,
                },
                scale_factor: scale,
            }
        })
        .collect();
    if !displays.iter().any(|d| d.primary)
        && let Some(d) = displays.first_mut()
    {
        d.primary = true;
    }
    let global_unit = if points { GlobalUnit::LogicalPoints } else { GlobalUnit::PhysicalPixels };
    Ok(Topology {
        topology_revision: 1,
        global_unit,
        displays,
    })
}

fn windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .filter(|(l, _)| l.starts_with(PREFIX))
        .map(|(_, w)| w)
        .collect()
}

fn place(window: &WebviewWindow, d: &Display) -> tauri::Result<()> {
    if cfg!(target_os = "macos") {
        window.set_position(tauri::LogicalPosition::new(d.position.x, d.position.y))?;
        window.set_size(tauri::LogicalSize::new(d.logical_size.width, d.logical_size.height))
    } else {
        window.set_position(tauri::PhysicalPosition::new(d.position.x as i32, d.position.y as i32))?;
        window.set_size(tauri::PhysicalSize::new(d.physical_size.width as u32, d.physical_size.height as u32))
    }
}

pub fn sync(app: &AppHandle, topology: &Topology) -> tauri::Result<()> {
    for window in windows(app) {
        if !topology.displays.iter().any(|d| label(&d.id) == window.label()) {
            window.destroy()?;
        }
    }
    for d in &topology.displays {
        let label = label(&d.id);
        if let Some(window) = app.get_webview_window(&label) {
            place(&window, d)?;
            platform::prepare(&window, false);
            continue;
        }
        let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("overlay.html".into()))
            .title("OverlayKit Overlay")
            .transparent(true)
            .decorations(false)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .focused(false)
            .focusable(false)
            .visible(false)
            .build()?;
        place(&window, d)?;
        window.set_ignore_cursor_events(true)?;
        platform::prepare(&window, true);
    }
    Ok(())
}

pub fn refresh(app: &AppHandle) {
    let Ok(topology) = read_topology(app) else { return };
    if topology.displays.is_empty() {
        return;
    }
    if let Err(e) = sync(app, &topology) {
        eprintln!("could not update overlay windows: {e}");
    }
    app.state::<Controller>().topology(topology);
}

pub fn set_interactive(app: &AppHandle, interactive: bool) {
    let windows = windows(app);
    let cursor = app.cursor_position().ok();
    let under = |w: &WebviewWindow| {
        let (Some(c), Ok(p), Ok(s)) = (cursor, w.outer_position(), w.outer_size()) else {
            return false;
        };
        let (x, y) = (c.x - p.x as f64, c.y - p.y as f64);
        x >= 0.0 && y >= 0.0 && x < s.width as f64 && y < s.height as f64
    };
    let focused = windows.iter().position(under).unwrap_or(0);
    for (i, window) in windows.iter().enumerate() {
        platform::set_interactive(window, interactive, i == focused);
    }
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    for window in windows(app) {
        platform::set_visible(&window, visible);
    }
}
