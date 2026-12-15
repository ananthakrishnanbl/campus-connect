use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_keyring_store::KeyringExt;
use uuid::Uuid;

use crate::{
    websocket,
    api::auth,
    appstate::{AppState, Auth, Session, User},
    errors::AppResult,
};

const REFRESH_TOKEN_KEY: &str = "auth.refresh_token";
const USER_ID_KEY: &str = "auth.user_id";

#[derive(Clone,Serialize)]
pub struct UserInfo {
    username: String,
    profile_pic: Option<String>,
}

async fn start_session(app: &AppHandle, state: &AppState, user: User) -> UserInfo {
    let store = &app.keyring().store;

    for (key, value) in [
        (REFRESH_TOKEN_KEY, user.tokens.refresh_tokens.to_string()),
        (USER_ID_KEY, user.id.to_string()),
    ] {
        match store.set_password(key, &value) {
            Err(error) => {
                eprintln!("[ERROR] {}: keyring write failed: {:?}", key, error);
            }
            Ok(()) => match store.get_password(key) {
                Ok(Some(saved)) if saved == value => {
                    println!("[INFO] {}: saved and read back", key);
                }
                result => {
                    eprintln!(
                        "[ERROR] {}: written but could not be read back: {:?}",
                        key, result
                    );
                }
            },
        }
    }

    let info = UserInfo {
        username: user.username.clone(),
        profile_pic: user.profile_pic.clone(),
    };

    let token=user.tokens.access_tokens.clone();
    let url=state.config.http_url.replacen("http", "ws", 1) + "/ws";


    *state.session.write().await = Some(Session { user, ws_tx: None });
    *state.auth.write().await = Auth::LoggedIn;

    let app=app.clone();

    tauri::async_runtime::spawn(async move {
        if let Err(e) = websocket::ws_connect(&app, &url, &token).await {
            eprintln!("[ERROR] ws ended with error: {e:?}");
        }
    });

    info
}

#[tauri::command]
pub async fn login(
    app: AppHandle,
    state: State<'_, AppState>,
    username: Option<String>,
    email: Option<String>,
    password: String,
) -> AppResult<UserInfo> {
    let request = auth::LoginRequest {
        username,
        email,
        password,
    };
    let user = auth::login(&state.config.http_url, &state.http, &request).await?;
    Ok(start_session(&app, &state, user).await)
}

#[tauri::command]
pub async fn register(
    app: AppHandle,
    state: State<'_, AppState>,
    username: String,
    name: String,
    email: String,
    password: String,
    bio: Option<String>,
    profile_pic: Option<String>,
    gender: Option<String>,
) -> AppResult<UserInfo> {
    let request = auth::RegisterRequest {
        username,
        name,
        email,
        password,
        bio,
        profile_pic,
        gender,
    };
    let user = auth::register(&state.config.http_url, &state.http, &request).await?;
    Ok(start_session(&app, &state, user).await)
}

#[tauri::command]
pub async fn is_authenticated(state: State<'_, AppState>) -> AppResult<&'static str> {
    let status = match *state.auth.read().await {
        Auth::Loading => "loading",
        Auth::LoggedIn | Auth::OfflineLoggedIn => "logged-in",
        Auth::LoggedOut | Auth::OfflineLoggedOut => "not-logged-in",
    };
    Ok(status)
}

pub async fn authenticate(
    app: &AppHandle,
    state: &AppState,
    refresh_token: String,
    user_id: Uuid,
) -> AppResult<()> {
    let request = auth::RefreshRequest {
        refresh_token,
        user_id,
    };

    match auth::refresh(&state.config.http_url, &state.http, &request).await {
        Ok(user) => {
            let info=start_session(app, state, user).await;
            let _=app.emit("authenticated", info)?;
            Ok(())
        }
        Err(error) => {
            let requires_login = error.requires_login();
            tracing::error!(?error, requires_login, "refresh failed");

            let status = if requires_login {
                tracing::warn!("server rejected the token, deleting saved credentials");
                let store = &app.keyring().store;
                for key in [REFRESH_TOKEN_KEY, USER_ID_KEY] {
                    if let Err(_) = store.delete(key) {
                        eprintln!("[ERROR] {}: keyring delete failed: {:?}", key, error);
                    }
                }
                Auth::LoggedOut
            } else {
                Auth::OfflineLoggedOut // keep the token for next time
            };
            *state.auth.write().await = status; // set the state before telling the UI
            let _ = app.emit("not-authenticated", &*state.auth.read().await)?;
            Err(error)
        }
    }
}