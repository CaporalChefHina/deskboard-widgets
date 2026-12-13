//! Typed domain errors.
//!
//! Every failure the front can see is an [`ErrorCode`]. The front receives `{ code, detail }`
//! and shows the translated message from `src/lib/errors/messages.ts`, whose type requires
//! one message per code: adding a variant here without a message breaks `npm run check`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Exhaustive list of error codes sent to the front. Serialized in camelCase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ErrorCode {
    /// Unexpected failure; the detail holds the technical message.
    Internal,
    /// A command received an argument it cannot use.
    InvalidArgument,
    /// `config.json` could not be written.
    ConfigWrite,
    /// `config.json` comes from a newer version of the app: shown read-only.
    ConfigTooNew,
    /// `config.json` was unreadable and the previous version (`.bak`) was restored.
    ConfigRecoveredFromBackup,
    /// Neither `config.json` nor its backup were readable: the config starts over.
    ConfigReset,
    /// A window could not be created.
    WindowCreate,
    /// No widget has the given id (it was probably deleted meanwhile).
    WidgetNotFound,
    /// The URL scheme is not one Deskboard may open (`file:`, `javascript:`…).
    UrlNotAllowed,
    /// Windows could not open the link or the folder.
    OpenFailed,
    /// The action's folder does not exist (moved or deleted).
    FolderNotFound,
    /// The action's program cannot be found.
    ProgramNotFound,
    /// The action is missing what it needs (folder, URL or program).
    ActionInvalid,
    /// No Linear API key is stored yet.
    LinearKeyMissing,
    /// Linear refused the API key.
    LinearKeyInvalid,
    /// Too many requests to Linear; Deskboard waits before trying again.
    LinearRateLimited,
    /// Linear could not be reached (offline, timeout).
    LinearUnreachable,
    /// Linear answered with an error.
    LinearApi,
    /// The Windows Credential Manager could not be read or written.
    SecretStore,
    /// A pasted or dropped image is not a PNG, JPEG, GIF or WebP, or is too large.
    ImageInvalid,
    /// An image could not be saved next to the config.
    ImageWrite,
    /// A tasks module sends tickets nowhere valid (no Linear project, bad `owner/repo`).
    TicketTargetInvalid,
    /// No GitHub token is stored yet.
    GithubTokenMissing,
    /// GitHub refused the token (or it lacks the right to create issues).
    GithubTokenInvalid,
    /// GitHub could not be reached (offline, timeout).
    GithubUnreachable,
    /// GitHub answered with an error (unknown repository, rate limit…).
    GithubApi,
}

/// Error returned by every Tauri command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, thiserror::Error)]
#[error("{code:?}{}", detail.as_deref().map(|d| format!(": {d}")).unwrap_or_default())]
#[ts(export)]
pub struct AppError {
    pub code: ErrorCode,
    /// Technical detail for the tooltip and the logs; never translated, never a secret.
    pub detail: Option<String>,
}

impl AppError {
    pub fn new(code: ErrorCode) -> Self {
        Self { code, detail: None }
    }

    pub fn with_detail(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: Some(detail.into()),
        }
    }
}

impl From<ErrorCode> for AppError {
    fn from(code: ErrorCode) -> Self {
        Self::new(code)
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_code_and_detail() {
        let error = AppError::with_detail(ErrorCode::InvalidArgument, "width must be positive");
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            serde_json::json!({ "code": "invalidArgument", "detail": "width must be positive" })
        );
    }

    #[test]
    fn serializes_a_missing_detail_as_null() {
        let value = serde_json::to_value(AppError::new(ErrorCode::Internal)).unwrap();
        assert_eq!(
            value,
            serde_json::json!({ "code": "internal", "detail": null })
        );
    }

    #[test]
    fn displays_code_and_detail() {
        assert_eq!(AppError::new(ErrorCode::Internal).to_string(), "Internal");
        assert_eq!(
            AppError::with_detail(ErrorCode::Internal, "boom").to_string(),
            "Internal: boom"
        );
    }
}
