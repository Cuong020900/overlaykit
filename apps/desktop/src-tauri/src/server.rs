use crate::controller::{Controller, Origin};
use overlay_core::{PROTOCOL_VERSION, Response, reject_user_session, validate};
use overlay_ipc::{Incoming, Listener, receive, send};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tokio::sync::Semaphore;

const MAX_CONNECTIONS: usize = 32;

pub async fn run(app: AppHandle) {
    let mut listener = match Listener::bind() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("could not open the local IPC endpoint: {e}");
            app.exit(1);
            return;
        }
    };
    let controller = app.state::<Controller>().inner().clone();
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    let mut next = 1;
    loop {
        let Ok(slot) = slots.clone().acquire_owned().await else { return };
        let mut conn = match listener.accept().await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("IPC accept failed: {e}");
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            }
        };
        let id = next;
        next += 1;
        let controller = controller.clone();
        tauri::async_runtime::spawn(async move {
            controller.connected().await;
            loop {
                let response = match receive(&mut conn).await {
                    Incoming::Closed => break,
                    Incoming::Rejected(r) => r,
                    Incoming::Request(r) => {
                        let result = match validate::session_id(&r.client).and_then(|_| reject_user_session(&r.client)) {
                            Ok(()) => {
                                controller
                                    .execute(
                                        r.command,
                                        Origin {
                                            session: r.client,
                                            connection: id,
                                        },
                                    )
                                    .await
                            }
                            Err(e) => Err(e),
                        };
                        let (ok, error) = match result {
                            Ok(v) => (Some(v), None),
                            Err(e) => (None, Some(e)),
                        };
                        Response {
                            v: PROTOCOL_VERSION,
                            id: r.id,
                            ok,
                            error,
                        }
                    }
                };
                if !send(&mut conn, &response).await {
                    break;
                }
            }
            controller.disconnected(id).await;
            drop(slot);
        });
    }
}
