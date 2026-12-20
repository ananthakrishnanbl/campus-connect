use std::time::Duration;

use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use tokio::sync::{Mutex, Notify, RwLock, mpsc};
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

use crate::{api::client::ApiClient, config::Config, errors::AppResult};

/// Field names match the backend's JSON.
#[derive(Clone, Deserialize)]
pub struct Tokens {
    pub access_tokens: String,
    pub refresh_tokens: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Auth {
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
    /// All backend HTTP calls go through this (base url, `check`, bearer header).
    pub api: ApiClient,
    /// Kept so your existing users/friends api code still compiles.
    /// Move those calls onto `ApiClient` when you get to them, then delete this field.
    pub http: reqwest::Client,
    pub db: SqlitePool,
    pub auth: RwLock<Auth>,
    /// `None` when logged out.
    pub session: RwLock<Option<Session>>,
    /// Signalled when the server rejects the session's token.
    pub session_expired: Notify,
    /// The running websocket reconnect loop, so `session::begin/end` can replace or stop it.
    pub ws_task: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
}

impl AppState {
    pub async fn new(config: Config) -> AppResult<Self> {
        let http = reqwest::Client::builder()
            .connect_timeout(config.connect_timeout)
            .timeout(config.request_timeout)
            .build()?;
        let api = ApiClient::new(config.http_url.clone(), http.clone());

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

        // Create/upgrade the tables once at startup (it used to run on every login/register).
        crate::db::create_tables(&db).await?;

        Ok(Self {
            config,
            api,
            http,
            db,
            auth: RwLock::new(Auth::Loading),
            session: RwLock::new(None),
            session_expired: Notify::new(),
            ws_task: Mutex::new(None),
        })
    }
}
