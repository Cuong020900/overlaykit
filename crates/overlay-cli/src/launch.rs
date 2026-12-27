use overlay_core::*;
use overlay_ipc::Client;
use serde_json::{Value, json};
use std::process::{Command as Process, Stdio};
use std::time::Duration;

pub async fn start() -> Result<Value> {
    if Client::connect("cli").await.is_ok() {
        return Ok(json!({ "started": false, "running": true }));
    }
    let failed = |m: String| OverlayError::new(ErrorCode::Unavailable, m);
    let here = std::env::current_exe().map_err(|e| failed(e.to_string()))?;
    let desktop = here.with_file_name(format!("overlaykit-desktop{}", std::env::consts::EXE_SUFFIX));
    if !desktop.exists() {
        return Err(failed(format!("{} was not found, start OverlayKit from your applications", desktop.display())));
    }
    let mut process = Process::new(&desktop);
    process.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x8;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
        process.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
        keep_handles_private();
    }
    process.spawn().map_err(|e| failed(format!("could not start {}: {e}", desktop.display())))?;
    for _ in 0..100 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        if Client::connect("cli").await.is_ok() {
            return Ok(json!({ "started": true, "running": true }));
        }
    }
    Err(failed("the desktop app did not open its IPC endpoint within 10 seconds".into()))
}

#[cfg(windows)]
fn keep_handles_private() {
    use windows::Win32::Foundation::{HANDLE_FLAG_INHERIT, HANDLE_FLAGS, SetHandleInformation};
    use windows::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE};
    for id in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        unsafe {
            if let Ok(handle) = GetStdHandle(id) {
                let _ = SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0));
            }
        }
    }
}
