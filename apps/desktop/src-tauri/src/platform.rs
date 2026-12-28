#[cfg(target_os = "macos")]
pub use mac::*;
#[cfg(windows)]
pub use win::*;

#[cfg(windows)]
mod win {
    use crate::overlay;
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicPtr, Ordering};
    use std::sync::mpsc::{Sender, channel};
    use std::time::Duration;
    use tauri::{AppHandle, WebviewWindow};
    use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    static PREVIOUS: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
    static CHANGED: OnceLock<Sender<()>> = OnceLock::new();
    static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

    pub fn prepare(window: &WebviewWindow, show: bool) {
        let window = window.clone();
        let _ = window.clone().run_on_main_thread(move || unsafe {
            let Ok(handle) = window.hwnd() else { return };
            let hwnd = HWND(handle.0);
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let style = (style & !(WS_EX_APPWINDOW.0 as isize)) | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
            let _ = SetPropW(hwnd, w!("NonRudeHWND"), Some(HANDLE(std::ptr::without_provenance_mut(1))));
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            if show {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        });
    }

    pub fn set_interactive(window: &WebviewWindow, interactive: bool, focus: bool) {
        let window = window.clone();
        let _ = window.clone().run_on_main_thread(move || unsafe {
            let Ok(handle) = window.hwnd() else { return };
            let hwnd = HWND(handle.0);
            let passive = (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT).0 as isize;
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, if interactive { style & !passive } else { style | passive });
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            if !focus {
                return;
            }
            if interactive {
                PREVIOUS.store(GetForegroundWindow().0, Ordering::Relaxed);
                let _ = SetForegroundWindow(hwnd);
                let _ = window.as_ref().set_focus();
            } else {
                let previous = HWND(PREVIOUS.swap(std::ptr::null_mut(), Ordering::Relaxed));
                if !previous.is_invalid() {
                    let _ = SetForegroundWindow(previous);
                }
            }
        });
    }

    pub fn set_visible(window: &WebviewWindow, visible: bool) {
        let window = window.clone();
        let _ = window.clone().run_on_main_thread(move || unsafe {
            if let Ok(handle) = window.hwnd() {
                let _ = ShowWindow(HWND(handle.0), if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
        });
    }

    extern "system" fn listen(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let resumed = message == WM_POWERBROADCAST && w.0 as u32 == PBT_APMRESUMEAUTOMATIC;
        let changed = matches!(message, WM_DISPLAYCHANGE | WM_DPICHANGED) || resumed || Some(&message) == TASKBAR_CREATED.get();
        if changed && let Some(tx) = CHANGED.get() {
            let _ = tx.send(());
        }
        unsafe { DefWindowProcW(hwnd, message, w, l) }
    }

    pub fn watch_displays(app: AppHandle) {
        let (tx, rx) = channel();
        let _ = CHANGED.set(tx);
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                while rx.recv_timeout(Duration::from_millis(250)).is_ok() {}
                overlay::refresh(&app);
            }
        });
        std::thread::spawn(|| unsafe {
            let _ = TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
            let Ok(module) = GetModuleHandleW(None) else { return };
            let class = WNDCLASSW {
                lpfnWndProc: Some(listen),
                hInstance: module.into(),
                lpszClassName: w!("OverlayKitWatcher"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let created = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class.lpszClassName,
                w!(""),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(class.hInstance),
                None,
            );
            if created.is_err() {
                return;
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                DispatchMessageW(&message);
            }
        });
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use crate::overlay;
    use block2::RcBlock;
    use objc2_foundation::{NSNotificationCenter, NSString};
    use std::ptr::NonNull;
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use tauri::{AppHandle, Manager, WebviewWindow};
    use tauri_nspanel::objc2_app_kit::{NSWindowCollectionBehavior, NSWindowStyleMask};
    use tauri_nspanel::{ManagerExt, WebviewWindowExt, tauri_panel};

    tauri_panel! {
        panel!(OverlayPanel {
            config: {
                can_become_key_window: true,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }

    const SCREEN_SAVER_LEVEL: i64 = 1000;

    pub fn prepare(window: &WebviewWindow, show: bool) {
        let window = window.clone();
        let _ = window.clone().run_on_main_thread(move || {
            if !show {
                return;
            }
            let Ok(panel) = window.to_panel::<OverlayPanel>() else { return };
            if let Err(e) = panel.set_style_mask(NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel) {
                eprintln!("could not make the overlay panel non-activating: {e:?}");
            }
            panel.set_level(SCREEN_SAVER_LEVEL);
            panel.set_hides_on_deactivate(false);
            panel.set_ignores_mouse_events(true);
            panel.set_has_shadow(false);
            panel.set_collection_behavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::CanJoinAllApplications
                    | NSWindowCollectionBehavior::FullScreenAuxiliary
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle,
            );
            panel.order_front_regardless();
        });
    }

    pub fn set_interactive(window: &WebviewWindow, interactive: bool, focus: bool) {
        let window = window.clone();
        let _ = window.clone().run_on_main_thread(move || {
            let Ok(panel) = window.app_handle().get_webview_panel(window.label()) else {
                return;
            };
            panel.set_ignores_mouse_events(!interactive);
            if interactive && focus {
                panel.make_key_window();
                let _ = window.as_ref().set_focus();
            } else if !interactive {
                panel.hide();
                panel.order_front_regardless();
            }
        });
    }

    pub fn set_visible(window: &WebviewWindow, visible: bool) {
        let window = window.clone();
        let _ = window.clone().run_on_main_thread(move || {
            if let Ok(panel) = window.app_handle().get_webview_panel(window.label()) {
                if visible { panel.order_front_regardless() } else { panel.hide() }
            }
        });
    }

    pub fn watch_displays(app: AppHandle) {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                while rx.recv_timeout(Duration::from_millis(250)).is_ok() {}
                overlay::refresh(&app);
            }
        });
        let block = RcBlock::new(move |_: NonNull<NSNotification>| {
            let _ = tx.send(());
        });
        let name = NSString::from_str("NSApplicationDidChangeScreenParametersNotification");
        unsafe {
            let observer = NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(Some(&name), None, None, &block);
            std::mem::forget(observer);
        }
    }
}
