use serde::Serialize;
use tauri::State;

use crate::{
    api::auth, appstate::{AppState, Session}, errors::AppResult,
};

#[derive(Serialize)]
pub struct UserInfo{
    username: String,
    profile_pic: Option<String>
}

#[tauri::command]
pub async fn login(
    state: State<'_,AppState>, 
    username: Option<String>,
    email: Option<String>,
    password: String
)->AppResult<UserInfo>{
    let request=auth::LoginRequest{
        username,
        email,
        password
    };
    let userinfo=auth::login(
        &state.config.http_url,
        &state.http,
        &request
    ).await?;
    let info=UserInfo{
        username: userinfo.username.clone(),
        profile_pic: userinfo.profile_pic.clone()
    };
    let session=Session{
        user: userinfo,
        ws_tx: None
    };
    *state.session.write().await = Some(session);
    Ok(
        info
    )
}

#[tauri::command]
pub async fn register(
    state: State<'_,AppState>, 
    username: String,
    name: String,
    email: String,
    password: String,
    bio: Option<String>,
    profile_pic: Option<String>,
    gender: Option<String>,
)->AppResult<UserInfo>{
    let request=auth::RegisterRequest{
        username,
        name,
        email,
        password,
        bio,
        profile_pic,
        gender
    };
    let userinfo=auth::register(
        &state.config.http_url,
        &state.http,
        &request
    ).await?;
    let info=UserInfo{
        username: userinfo.username.clone(),
        profile_pic: userinfo.profile_pic.clone()
    };
    let session=Session{
        user: userinfo,
        ws_tx: None
    };
    *state.session.write().await = Some(session);
    Ok(
        info
    )
}

#[tauri::command]
pub async fn is_authenticated(state: State<'_, AppState>) -> AppResult<Option<UserInfo>> {
    let guard = state.session.read().await;

    Ok(guard.as_ref().map(|session| UserInfo {
        username: session.user.username.clone(),
        profile_pic: session.user.profile_pic.clone(),
    }))
}