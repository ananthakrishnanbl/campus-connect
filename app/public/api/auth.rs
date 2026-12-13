//! Register, login, logout. Saving the session is the caller's job.

use reqwest::Method;
use serde::{Deserialize, Serialize};

use super::client;
use crate::{
    appstate::{AppState, User},
    errors::AppResult,
};

// No `Debug` on these: they hold passwords.
#[derive(Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub bio: Option<String>,
    pub profile_pic: Option<String>,
    pub gender: Option<String>,
}

/// Set exactly one of `username` or `email`.
#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: Option<String>,
    pub email: Option<String>,
    pub password: String,
}

pub async fn register(state: &AppState, body: &RegisterRequest) -> AppResult<User> {
    let request = client::request(state, Method::POST, &["register"])?.json(body);
    client::json(client::send_public(request).await?).await
}

pub async fn login(state: &AppState, body: &LoginRequest) -> AppResult<User> {
    let request = client::request(state, Method::POST, &["login"])?.json(body);
    client::json(client::send_public(request).await?).await
}

/// Restores a login at app start, using a saved token. The server issues new tokens.
pub async fn resume(state: &AppState, token: &str) -> AppResult<User> {
    let request = client::request(state, Method::GET, &["auth", "me"])?.bearer_auth(token);
    client::json(client::send_public(request).await?).await
}

/// Revokes the refresh token on the server.
pub async fn logout(state: &AppState) -> AppResult<()> {
    let refresh_token = state
        .session
        .read()
        .await
        .as_ref()
        .map(|s| s.user.tokens.refresh_tokens.clone());
    let request = client::request(state, Method::POST, &["logout"])?
        .json(&serde_json::json!({ "refresh_token": refresh_token }));
    client::send(state, request).await?;
    Ok(())
}
