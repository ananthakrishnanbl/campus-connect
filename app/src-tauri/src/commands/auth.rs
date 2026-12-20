//! Tauri commands only: take arguments, call api/session, return. Nothing else lives here.
use tauri::{AppHandle, State};

use crate::{
    api::auth::{self, LoginRequest, RegisterRequest},
    appstate::{AppState, Auth},
    errors::AppResult,
    session::{self, UserInfo},
};

#[tauri::command]
pub async fn login(
    app: AppHandle,
    state: State<'_, AppState>,
    username: Option<String>,
    email: Option<String>,
    password: String,
) -> AppResult<UserInfo> {
    let request = LoginRequest { username, email, password };
    let user = auth::login(&state.api, &request).await?;
    Ok(session::begin(&app, user).await)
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
    let request = RegisterRequest { username, name, email, password, bio, profile_pic, gender };
    let user = auth::register(&state.api, &request).await?;
    Ok(session::begin(&app, user).await)
}

#[tauri::command]
pub async fn logout(app: AppHandle) -> AppResult<()> {
    session::end(&app).await;
    Ok(())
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
