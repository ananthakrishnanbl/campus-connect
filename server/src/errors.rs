use axum::{
    extract::{
        multipart::MultipartError,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::errors::ErrorKind as JwtErrorKind;
use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    // ---------- Auth ----------
    #[error("invalid email or password")]
    InvalidCredentials,
    #[error("missing authorization token")]
    MissingToken,
    #[error("invalid authorization token")]
    InvalidToken,
    #[error("token has expired")]
    TokenExpired,
    #[error("you are not allowed to perform this action")]
    Forbidden,

    // ---------- Validation / request ----------
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("invalid location: {0}")]
    InvalidLocation(String),
    #[error("unsupported or malformed file: {0}")]
    InvalidUpload(String),
    #[error("payload too large")]
    PayloadTooLarge,
    #[error("unsupported media type")]
    UnsupportedMediaType,

    // ---------- Resources ----------
    #[error("{0} not found")]
    NotFound(&'static str),
    #[error("email already registered")]
    EmailTaken,
    #[error("username already taken")]
    UsernameTaken,

    // ---------- Social graph ----------
    #[error("friend request already exists")]
    FriendRequestExists,
    #[error("you are already friends")]
    AlreadyFriends,
    #[error("you cannot send a request to yourself")]
    SelfRequest,
    #[error("users are not friends")]
    NotFriends,
    #[error("friend request is no longer pending")]
    RequestNotPending,
    #[error("user is blocked")]
    Blocked,
    #[error("user is outside the 1 km radius")]
    OutOfRange,
    #[error("location not set; update your location first")]
    LocationUnknown,

    // ---------- Chat / realtime ----------
    #[error("websocket error: {0}")]
    WebSocket(String),
    #[error("message payload is invalid: {0}")]
    InvalidMessage(String),
    #[error("recipient connection is unavailable")]
    RecipientOffline,

    // ---------- Rate limit ----------
    #[error("too many requests")]
    RateLimited,

    // ---------- Infrastructure (hidden from clients) ----------
    #[error("database error: {0}")]
    Database(#[source] sqlx::Error),
    #[error("password hashing error: {0}")]
    PasswordHash(String),
    #[error("jwt error: {0}")]
    Jwt(#[source] jsonwebtoken::errors::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("internal server error: {0}")]
    Internal(String),
}

// ---------- Convenience constructors ----------

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }
}

/// `opt.or_not_found("user")?` instead of `opt.ok_or(AppError::NotFound("user"))?`.
pub trait OptionExt<T> {
    fn or_not_found(self, what: &'static str) -> AppResult<T>;
}

impl<T> OptionExt<T> for Option<T> {
    fn or_not_found(self, what: &'static str) -> AppResult<T> {
        self.ok_or(AppError::NotFound(what))
    }
}

// ---------- Conversions ----------

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match &e {
            sqlx::Error::RowNotFound => AppError::NotFound("resource"),
            sqlx::Error::Database(db) if db.is_unique_violation() => {
                // Relies on Postgres default constraint names (e.g. `users_email_key`).
                match db.constraint() {
                    Some(c) if c.contains("email") => AppError::EmailTaken,
                    Some(c) if c.contains("username") => AppError::UsernameTaken,
                    Some(c) if c.contains("friend_request") => AppError::FriendRequestExists,
                    Some(c) if c.contains("friendship") => AppError::AlreadyFriends,
                    _ => AppError::BadRequest("duplicate entry".into()),
                }
            }
            sqlx::Error::Database(db) if db.is_foreign_key_violation() => {
                AppError::NotFound("referenced resource")
            }
            sqlx::Error::Database(db) if db.is_check_violation() => {
                AppError::Validation("value violates a constraint".into())
            }
            _ => AppError::Database(e),
        }
    }
}

impl From<argon2::password_hash::Error> for AppError {
    fn from(e: argon2::password_hash::Error) -> Self {
        use argon2::password_hash::Error as PhError;
        match e {
            // A failed verify means wrong password; everything else is a server problem.
            PhError::PasswordInvalid => AppError::InvalidCredentials,
            other => AppError::PasswordHash(other.to_string()),
        }
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(e: jsonwebtoken::errors::Error) -> Self {
        match e.kind() {
            JwtErrorKind::ExpiredSignature => AppError::TokenExpired,
            JwtErrorKind::InvalidToken
            | JwtErrorKind::InvalidSignature
            | JwtErrorKind::InvalidAlgorithm
            | JwtErrorKind::ImmatureSignature
            | JwtErrorKind::InvalidIssuer
            | JwtErrorKind::InvalidAudience
            | JwtErrorKind::InvalidSubject
            | JwtErrorKind::MissingRequiredClaim(_)
            | JwtErrorKind::Base64(_)
            | JwtErrorKind::Json(_)
            | JwtErrorKind::Utf8(_) => AppError::InvalidToken,
            // Key/config/crypto problems are our fault, not the client's.
            _ => AppError::Jwt(e),
        }
    }
}

/// Keep the status axum picked for a rejection where it matters (413 / 415),
/// otherwise fall back to a plain 400.
fn from_rejection(status: StatusCode, body: String) -> AppError {
    match status {
        StatusCode::PAYLOAD_TOO_LARGE => AppError::PayloadTooLarge,
        StatusCode::UNSUPPORTED_MEDIA_TYPE => AppError::UnsupportedMediaType,
        _ => AppError::BadRequest(body),
    }
}

impl From<JsonRejection> for AppError {
    fn from(e: JsonRejection) -> Self {
        from_rejection(e.status(), e.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(e: QueryRejection) -> Self {
        AppError::BadRequest(e.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(e: PathRejection) -> Self {
        AppError::BadRequest(e.body_text())
    }
}

impl From<MultipartError> for AppError {
    fn from(e: MultipartError) -> Self {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            AppError::PayloadTooLarge
        } else {
            AppError::InvalidUpload(e.body_text())
        }
    }
}

impl From<axum::Error> for AppError {
    fn from(e: axum::Error) -> Self {
        AppError::WebSocket(e.to_string())
    }
}

impl From<uuid::Error> for AppError {
    fn from(e: uuid::Error) -> Self {
        AppError::BadRequest(format!("invalid id: {e}"))
    }
}

impl From<getrandom::Error> for AppError {
    fn from(e: getrandom::Error) -> Self {
        AppError::Internal(format!("random number generator failure: {e}"))
    }
}

impl From<tokio::task::JoinError> for AppError {
    fn from(e: tokio::task::JoinError) -> Self {
        // e.g. a panicked `spawn_blocking` around argon2 hashing
        AppError::Internal(format!("background task failed: {e}"))
    }
}

// ---------- HTTP mapping ----------

#[derive(Serialize,Debug)]
struct ErrorBody {
    code: &'static str,
    message: String,
}

impl AppError {
    pub fn status(&self) -> StatusCode {
        use AppError::*;
        match self {
            InvalidCredentials | MissingToken | InvalidToken | TokenExpired => {
                StatusCode::UNAUTHORIZED
            }
            Forbidden | Blocked | NotFriends | OutOfRange => StatusCode::FORBIDDEN,
            Validation(_) | BadRequest(_) | InvalidLocation(_) | InvalidMessage(_)
            | SelfRequest | LocationUnknown | WebSocket(_) => StatusCode::BAD_REQUEST,
            InvalidUpload(_) => StatusCode::UNPROCESSABLE_ENTITY,
            PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            NotFound(_) => StatusCode::NOT_FOUND,
            EmailTaken | UsernameTaken | FriendRequestExists | AlreadyFriends
            | RequestNotPending => StatusCode::CONFLICT,
            RecipientOffline => StatusCode::SERVICE_UNAVAILABLE,
            RateLimited => StatusCode::TOO_MANY_REQUESTS,
            Database(_) | PasswordHash(_) | Jwt(_) | Io(_) | Serde(_) | Config(_)
            | Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Stable, machine-readable identifier clients can switch on.
    pub fn code(&self) -> &'static str {
        use AppError::*;
        match self {
            InvalidCredentials => "invalid_credentials",
            MissingToken => "missing_token",
            InvalidToken => "invalid_token",
            TokenExpired => "token_expired",
            Forbidden => "forbidden",
            Validation(_) => "validation_failed",
            BadRequest(_) => "bad_request",
            InvalidLocation(_) => "invalid_location",
            InvalidUpload(_) => "invalid_upload",
            PayloadTooLarge => "payload_too_large",
            UnsupportedMediaType => "unsupported_media_type",
            NotFound(_) => "not_found",
            EmailTaken => "email_taken",
            UsernameTaken => "username_taken",
            FriendRequestExists => "friend_request_exists",
            AlreadyFriends => "already_friends",
            SelfRequest => "self_request",
            NotFriends => "not_friends",
            RequestNotPending => "request_not_pending",
            Blocked => "blocked",
            OutOfRange => "out_of_range",
            LocationUnknown => "location_unknown",
            WebSocket(_) => "websocket_error",
            InvalidMessage(_) => "invalid_message",
            RecipientOffline => "recipient_offline",
            RateLimited => "rate_limited",
            // Listed explicitly (no `_ =>`) so adding a variant forces a decision here.
            Database(_) | PasswordHash(_) | Jwt(_) | Io(_) | Serde(_) | Config(_)
            | Internal(_) => "internal_error",
        }
    }

    /// Message that is safe to show to clients (no internals leaked).
    fn public_message(&self) -> String {
        if self.status().is_server_error() && self.status() != StatusCode::SERVICE_UNAVAILABLE {
            "something went wrong on our side".to_string()
        } else {
            self.to_string()
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        println!("{:#?}",self);
        let status = self.status();
        if status.is_server_error() {
            tracing::error!(error = %self, code = self.code(), "request failed");
        } else {
            tracing::debug!(error = %self, code = self.code(), "request rejected");
        }

        let body = ErrorBody {
            code: self.code(),
            message: self.public_message(),
        };
        let mut response = (status, Json(body)).into_response();

        if status == StatusCode::UNAUTHORIZED
            && matches!(
                self,
                AppError::MissingToken | AppError::InvalidToken | AppError::TokenExpired
            )
        {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        response
    }
}