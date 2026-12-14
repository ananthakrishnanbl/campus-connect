use serde::{Deserialize, Deserializer, Serialize};
use thiserror::Error;
use tokio_tungstenite::tungstenite::Error as WsError;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    // ---------- Sent by the server (must match the backend's `code()`) ----------
    InvalidCredentials,
    MissingToken,
    InvalidToken,
    TokenExpired,
    Forbidden,
    ValidationFailed,
    BadRequest,
    InvalidLocation,
    InvalidUpload,
    PayloadTooLarge,
    UnsupportedMediaType,
    NotFound,
    EmailTaken,
    UsernameTaken,
    FriendRequestExists,
    AlreadyFriends,
    SelfRequest,
    NotFriends,
    RequestNotPending,
    Blocked,
    OutOfRange,
    LocationUnknown,
    WebsocketError,
    InvalidMessage,
    RecipientOffline,
    RateLimited,
    InternalError,

    // ---------- Raised on the device ----------
    NetworkError,
    Timeout,
    InvalidResponse,
    ConnectionClosed,
    LocalDatabase,
    SecureStorage,
    Config,
    Io,
    ClientInternal,

    /// A code this app version does not know about.
    Unknown,
}

/// Lets an older app survive new server codes.
fn code_or_unknown<'de, D: Deserializer<'de>>(d: D) -> Result<ErrorCode, D::Error> {
    let raw = String::deserialize(d)?;
    let parsed: Result<ErrorCode, serde::de::value::Error> =
        ErrorCode::deserialize(serde::de::value::StrDeserializer::new(&raw));
    Ok(parsed.unwrap_or(ErrorCode::Unknown))
}

#[derive(Debug, Clone, Error, Serialize, Deserialize)]
#[error("{message}")]
pub struct AppError {
    #[serde(deserialize_with = "code_or_unknown")]
    pub code: ErrorCode,
    pub message: String,
    /// HTTP status, when the error came from a server response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            status: None,
        }
    }

    /// Logs the technical detail and gives the frontend a generic message.
    fn hidden(code: ErrorCode, message: &str, detail: impl std::fmt::Display) -> Self {
        tracing::error!(?code, %detail, "client error");
        Self::new(code, message)
    }

    pub fn not_logged_in() -> Self {
        Self::new(ErrorCode::MissingToken, "please log in")
    }

    pub fn secure_storage(detail: impl std::fmt::Display) -> Self {
        Self::hidden(
            ErrorCode::SecureStorage,
            "could not access secure storage",
            detail,
        )
    }

    pub fn config(detail: impl std::fmt::Display) -> Self {
        Self::hidden(ErrorCode::Config, "the app is misconfigured", detail)
    }

    pub fn internal(detail: impl std::fmt::Display) -> Self {
        Self::hidden(
            ErrorCode::ClientInternal,
            "something went wrong in the app",
            detail,
        )
    }

    /// The stored token is no longer usable: delete it and show the login screen.
    pub fn requires_login(&self) -> bool {
        use ErrorCode::*;
        matches!(self.code, MissingToken | InvalidToken | TokenExpired)
    }

    /// A temporary failure, worth retrying with backoff. Only retry writes
    /// that are safe to repeat (e.g. messages carrying a client-generated id).
    pub fn is_retryable(&self) -> bool {
        use ErrorCode::*;
        matches!(
            self.code,
            NetworkError | Timeout | ConnectionClosed | RateLimited | InternalError
        )
    }

    /// Builds an error from a non-2xx status and its body.
    pub fn from_server(status: u16, body: &[u8]) -> Self {
        if let Ok(mut err) = serde_json::from_slice::<AppError>(body) {
            err.status = Some(status);
            return err;
        }
        // No JSON body: a proxy, an unknown route, or a layer outside the handlers.
        use ErrorCode::*;
        let (code, message) = match status {
            401 => (InvalidToken, "please log in again"),
            403 => (Forbidden, "you are not allowed to do this"),
            404 => (NotFound, "not found"),
            408 | 504 => (Timeout, "the server took too long to respond"),
            413 => (PayloadTooLarge, "that file is too large"),
            429 => (RateLimited, "too many requests, try again shortly"),
            500..=599 => (InternalError, "something went wrong on the server"),
            _ => (InvalidResponse, "unexpected response from the server"),
        };
        Self {
            code,
            message: message.into(),
            status: Some(status),
        }
    }
}

/// Use after every request: `let res = check(client.post(url).send().await?).await?;`
pub async fn check(res: reqwest::Response) -> AppResult<reqwest::Response> {
    let status = res.status();
    if status.is_success() {
        return Ok(res);
    }
    let body = res.bytes().await.unwrap_or_default();
    Err(AppError::from_server(status.as_u16(), &body))
}

// ---------- Conversions ----------

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        use ErrorCode::*;
        if e.is_timeout() {
            Self::hidden(Timeout, "the request timed out", e)
        } else if e.is_builder() {
            Self::config(e)
        } else if e.is_decode() {
            Self::hidden(InvalidResponse, "unexpected response from the server", e)
        } else {
            Self::hidden(NetworkError, "cannot reach the server", e)
        }
    }
}

impl From<WsError> for AppError {
    fn from(e: WsError) -> Self {
        use ErrorCode::*;
        match e {
            WsError::ConnectionClosed | WsError::AlreadyClosed => {
                Self::new(ConnectionClosed, "chat connection closed")
            }
            WsError::Io(e) => Self::hidden(NetworkError, "cannot reach the server", e),
            // The server refused the upgrade, e.g. 401 for an expired token.
            WsError::Http(res) => Self::from_server(
                res.status().as_u16(),
                res.body().as_deref().unwrap_or_default(),
            ),
            WsError::Url(e) => Self::config(e),
            other => Self::hidden(WebsocketError, "chat connection failed", other),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => Self::new(ErrorCode::NotFound, "not found"),
            other => Self::hidden(
                ErrorCode::LocalDatabase,
                "could not access saved data",
                other,
            ),
        }
    }
}

impl From<sqlx::migrate::MigrateError> for AppError {
    fn from(e: sqlx::migrate::MigrateError) -> Self {
        Self::hidden(ErrorCode::LocalDatabase, "could not set up saved data", e)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::hidden(ErrorCode::InvalidResponse, "received unreadable data", e)
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::hidden(ErrorCode::Io, "could not read or write a file", e)
    }
}

impl From<url::ParseError> for AppError {
    fn from(e: url::ParseError) -> Self {
        Self::config(e)
    }
}

impl From<uuid::Error> for AppError {
    fn from(e: uuid::Error) -> Self {
        Self::new(ErrorCode::BadRequest, format!("invalid id: {e}"))
    }
}

impl From<tokio::time::error::Elapsed> for AppError {
    fn from(_: tokio::time::error::Elapsed) -> Self {
        Self::new(ErrorCode::Timeout, "the operation timed out")
    }
}

/// Sending into the WebSocket task's channel after that task has stopped.
impl<T> From<tokio::sync::mpsc::error::SendError<T>> for AppError {
    fn from(_: tokio::sync::mpsc::error::SendError<T>) -> Self {
        Self::new(ErrorCode::ConnectionClosed, "chat connection closed")
    }
}

impl From<tokio::task::JoinError> for AppError {
    fn from(e: tokio::task::JoinError) -> Self {
        Self::internal(e)
    }
}

impl From<tauri::Error> for AppError {
    fn from(e: tauri::Error) -> Self {
        Self::internal(e)
    }
}
