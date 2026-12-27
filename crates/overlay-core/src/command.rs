use crate::{AnnotationSpec, OverlayError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WriteOptions {
    #[serde(default)]
    pub wait_render: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topology_revision: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClearScope {
    Session(String),
    Display(String),
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    GetStatus,
    GetDisplays,
    Create {
        annotation: Value,
        #[serde(default)]
        options: WriteOptions,
    },
    Batch {
        annotations: Vec<Value>,
        #[serde(default)]
        session_id: Option<String>,
        #[serde(default)]
        duration_ms: Option<u64>,
        #[serde(default)]
        options: WriteOptions,
    },
    Update {
        id: String,
        patch: Value,
        #[serde(default)]
        transition_ms: u64,
        #[serde(default)]
        options: WriteOptions,
    },
    Remove {
        id: String,
    },
    Clear {
        scope: ClearScope,
    },
    List {
        #[serde(default)]
        session_id: Option<String>,
        #[serde(default)]
        display_id: Option<String>,
    },
    CreateSession {
        #[serde(default)]
        session_id: Option<String>,
        #[serde(default)]
        bind_to_connection: bool,
    },
    EndSession {
        session_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub v: u32,
    pub id: u64,
    pub client: String,
    pub command: Command,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub v: u32,
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ok: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<OverlayError>,
}

pub fn parse_spec(value: Value) -> crate::Result<AnnotationSpec> {
    serde_json::from_value(value).map_err(|e| OverlayError::new(crate::ErrorCode::InvalidInput, e.to_string()))
}
