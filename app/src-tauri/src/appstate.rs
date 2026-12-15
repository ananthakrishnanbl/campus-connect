use std::time::Duration;

use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use tokio::sync::{Notify, RwLock, mpsc};
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

use crate::{config::Config, errors::AppResult};

/// Field names match the backend's JSON.
#[derive(Clone, Deserialize)]
pub struct Tokens {
    pub access_tokens: String,
    pub refresh_tokens: String,
}

#[derive(Clone,Serialize,Deserialize)]
pub enum Auth{
    LoggedIn,
    LoggedOut,
    OfflineLoggedIn,
    OfflineLoggedOut,
    Loading,
}

/// What `/login` returns.
#[derive(Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub profile_pic: Option<String>,
    /// Never sent to the frontend.
    #[serde(skip_serializing)]
    pub tokens: Tokens,
}

/// Exists only while a user is logged in.
pub struct Session {
    pub user: User,
    /// `None` until the WebSocket is connected.
    pub ws_tx: Option<mpsc::Sender<Message>>,
}

pub struct AppState {
    pub config: Config,
    pub http: reqwest::Client,
    pub db: SqlitePool,
    pub auth: RwLock<Auth>,
    /// `None` when logged out.
    pub session: RwLock<Option<Session>>,
    /// Signalled when the server rejects the session's token.
    pub session_expired: Notify,
}

impl AppState {
    pub async fn new(config: Config) -> AppResult<Self> {
        let http = reqwest::Client::builder()
            .connect_timeout(config.connect_timeout)
            .timeout(config.request_timeout)
            .build()?;

        std::fs::create_dir_all(&config.app_data_dir)?;
        let options = SqliteConnectOptions::new()
            .filename(config.app_data_dir.join("campus_connect.db"))
            .create_if_missing(true)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let db = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(options)
            .await?;
        let auth=Auth::Loading;
        Ok(Self {
            config,
            http,
            db,
            auth: RwLock::new(auth),
            session: RwLock::new(None),
            session_expired: Notify::new(),
        })
    }
}
