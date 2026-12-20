//! Who is logged in, and the lifecycle of that login.
//! (This is what used to be `start_session` / `authenticate` inside commands/auth.rs.)
pub mod credentials;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::{
    api,
    appstate::{AppState, Auth, Session, User},
    errors::{AppError, AppResult},
    websocket,
};

/// What the frontend is allowed to see about the user.
#[derive(Clone, Serialize)]
pub struct UserInfo {
    pub username: String,
    pub profile_pic: Option<String>,
}

/// App start: keyring -> refresh -> `begin`. Called once from `lib.rs`.
pub async fn restore(app: &AppHandle) {
    let state = app.state::<AppState>();
    match credentials::load(app) {
        Some((token, user_id)) => {
            if let Err(error) = refresh(app, &state, token, user_id).await {
                tracing::warn!(%error, "could not restore session");
            }
        }
        None => set_auth(app, &state, Auth::LoggedOut).await,
    }
}

/// A user is now logged in (fresh login, register, or successful refresh).
pub async fn begin(app: &AppHandle, user: User) -> UserInfo {
    let state = app.state::<AppState>();
    credentials::save(app, &user);

    let info = UserInfo {
        username: user.username.clone(),
        profile_pic: user.profile_pic.clone(),
    };

    *state.session.write().await = Some(Session { user, ws_tx: None });
    *state.auth.write().await = Auth::LoggedIn;

    // Exactly one websocket loop at a time.
    let mut task = state.ws_task.lock().await;
    if let Some(old) = task.take() {
        old.abort();
    }
    let ws_app = app.clone();
    *task = Some(tauri::async_runtime::spawn(async move {
        websocket::run(ws_app).await;
    }));

    info
}

/// Logout, or the server said the session is dead.
pub async fn end(app: &AppHandle) {
    let state = app.state::<AppState>();
    credentials::clear(app);
    if let Some(task) = state.ws_task.lock().await.take() {
        task.abort();
    }
    *state.session.write().await = None;
    set_auth(app, &state, Auth::LoggedOut).await;
    // Local chats and conversations are kept on purpose: they are keyed by user_id,
    // and logging back in as the same user finds them again.
}

/// Get fresh tokens for the running session without restarting the websocket.
/// Used by the websocket loop when the access token has expired.
pub async fn renew_tokens(app: &AppHandle) -> AppResult<()> {
    let state = app.state::<AppState>();
    let (refresh_token, user_id) = credentials::load(app).ok_or_else(AppError::not_logged_in)?;
    let request = api::auth::RefreshRequest { refresh_token, user_id };
    let user = api::auth::refresh(&state.api, &request).await?;

    credentials::save(app, &user);
    if let Some(session) = state.session.write().await.as_mut() {
        session.user = user; // keeps ws_tx
    }
    Ok(())
}

async fn refresh(
    app: &AppHandle,
    state: &AppState,
    refresh_token: String,
    user_id: Uuid,
) -> AppResult<()> {
    let request = api::auth::RefreshRequest { refresh_token, user_id };
    match api::auth::refresh(&state.api, &request).await {
        Ok(user) => {
            let info = begin(app, user).await;
            app.emit("authenticated", info)?;
            Ok(())
        }
        Err(error) => {
            if error.requires_login() {
                tracing::warn!("server rejected the token, deleting saved credentials");
                credentials::clear(app);
                set_auth(app, state, Auth::LoggedOut).await;
            } else {
                // Network problem: keep the token for next time.
                set_auth(app, state, Auth::OfflineLoggedOut).await;
            }
            Err(error)
        }
    }
}

/// Set the state first, then tell the UI.
async fn set_auth(app: &AppHandle, state: &AppState, auth: Auth) {
    *state.auth.write().await = auth.clone();
    let _ = app.emit("not-authenticated", auth);
}

// ---------- helpers used by services / websocket ----------

pub async fn access_token(state: &AppState) -> AppResult<String> {
    match state.session.read().await.as_ref() {
        Some(s) => Ok(s.user.tokens.access_tokens.clone()),
        None => Err(AppError::not_logged_in()),
    }
}

pub async fn user_id(state: &AppState) -> AppResult<Uuid> {
    match state.session.read().await.as_ref() {
        Some(s) => Ok(s.user.id),
        None => Err(AppError::not_logged_in()),
    }
}
