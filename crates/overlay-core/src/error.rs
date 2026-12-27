use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidInput,
    NotFound,
    UnknownDisplay,
    StaleTopology,
    AmbiguousCoordinates,
    LimitExceeded,
    RateLimited,
    Paused,
    Forbidden,
    Timeout,
    Unavailable,
    VersionMismatch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayError {
    pub code: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
}

pub type Result<T, E = OverlayError> = std::result::Result<T, E>;

impl OverlayError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            field: None,
            index: None,
        }
    }

    pub fn invalid(field: &str, message: impl Into<String>) -> Self {
        Self {
            field: Some(field.into()),
            ..Self::new(ErrorCode::InvalidInput, message)
        }
    }
}

impl std::fmt::Display for OverlayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = serde_json::to_value(self.code).unwrap_or_default();
        write!(f, "{}: {}", code.as_str().unwrap_or("error"), self.message)?;
        if let Some(field) = &self.field {
            write!(f, " (field {field})")?;
        }
        if let Some(index) = self.index {
            write!(f, " (item {index})")?;
        }
        Ok(())
    }
}

impl std::error::Error for OverlayError {}
