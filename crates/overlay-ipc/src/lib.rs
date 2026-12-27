mod transport;

use futures_util::{SinkExt, StreamExt};
use overlay_core::*;
use serde_json::Value;
use std::io;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::codec::{Framed, LinesCodec, LinesCodecError};

pub use transport::{Listener, data_dir};

pub const MAX_MESSAGE: usize = 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(5);

pub trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}

pub type Connection = Framed<Box<dyn Stream>, LinesCodec>;

fn framed(stream: Box<dyn Stream>) -> Connection {
    Framed::new(stream, LinesCodec::new_with_max_length(MAX_MESSAGE))
}

pub enum Incoming {
    Request(Request),
    Rejected(Response),
    Closed,
}

pub async fn receive(conn: &mut Connection) -> Incoming {
    let reject = |id, error| {
        Incoming::Rejected(Response {
            v: PROTOCOL_VERSION,
            id,
            ok: None,
            error: Some(error),
        })
    };
    match conn.next().await {
        Some(Ok(line)) => {
            let value: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(e) => return reject(0, OverlayError::new(ErrorCode::InvalidInput, e.to_string())),
            };
            let id = value["id"].as_u64().unwrap_or(0);
            if value["v"] != PROTOCOL_VERSION {
                return reject(
                    id,
                    OverlayError::new(ErrorCode::VersionMismatch, format!("protocol version {PROTOCOL_VERSION} is required")),
                );
            }
            match serde_json::from_value(value) {
                Ok(r) => Incoming::Request(r),
                Err(e) => reject(id, OverlayError::new(ErrorCode::InvalidInput, e.to_string())),
            }
        }
        Some(Err(LinesCodecError::MaxLineLengthExceeded)) => reject(0, OverlayError::new(ErrorCode::LimitExceeded, "message exceeds 1 MiB")),
        _ => Incoming::Closed,
    }
}

pub async fn send(conn: &mut Connection, response: &Response) -> bool {
    match serde_json::to_string(response) {
        Ok(line) => conn.send(line).await.is_ok(),
        Err(_) => false,
    }
}

pub struct Client {
    conn: Connection,
    name: String,
    next: u64,
}

impl Client {
    pub async fn connect(name: &str) -> io::Result<Self> {
        Ok(Self {
            conn: framed(transport::connect().await?),
            name: name.into(),
            next: 1,
        })
    }

    pub async fn request(&mut self, command: Command) -> Result<Value> {
        let lost = || OverlayError::new(ErrorCode::Unavailable, "connection to the OverlayKit desktop app was lost");
        let id = self.next;
        self.next += 1;
        let request = Request {
            v: PROTOCOL_VERSION,
            id,
            client: self.name.clone(),
            command,
        };
        let line = serde_json::to_string(&request).map_err(|e| OverlayError::new(ErrorCode::InvalidInput, e.to_string()))?;
        if line.len() > MAX_MESSAGE {
            return Err(OverlayError::new(ErrorCode::LimitExceeded, "message exceeds 1 MiB"));
        }
        let exchange = async {
            self.conn.send(line).await.map_err(|_| lost())?;
            loop {
                let line = self.conn.next().await.ok_or_else(lost)?.map_err(|_| lost())?;
                let response: Response = serde_json::from_str(&line).map_err(|_| lost())?;
                if response.id == id || response.id == 0 {
                    return match response.error {
                        Some(e) => Err(e),
                        None => Ok(response.ok.unwrap_or(Value::Null)),
                    };
                }
            }
        };
        tokio::time::timeout(TIMEOUT, exchange)
            .await
            .unwrap_or_else(|_| Err(OverlayError::new(ErrorCode::Timeout, "the desktop app did not answer within 5 seconds")))
    }
}
