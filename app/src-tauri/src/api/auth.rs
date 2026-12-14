use crate::{
    appstate::User,
    errors::{self, AppResult},
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: Option<String>,
    pub email: Option<String>,
    pub password: String,
}

#[derive(Serialize,Deserialize)]
pub struct RefreshRequest{
    pub refresh_token: String,
    pub user_id: Uuid
}

pub async fn register(url: &str, http: &Client, request: &RegisterRequest) -> AppResult<User> {
    let response = http
        .post(format!("{url}/register"))
        .json(request)
        .send()
        .await?;
    let response = errors::check(response).await?;
    Ok(response.json().await?)
}

pub async fn login(url: &str, http: &Client, request: &LoginRequest) -> AppResult<User> {
    let response = http
        .post(format!("{url}/login"))
        .json(request)
        .send()
        .await?;
    let response = errors::check(response).await?;
    Ok(response.json().await?)
}

pub async fn refresh(url: &str, http: &Client, request: &RefreshRequest) -> AppResult<User> {
    let response = http
        .post(format!("{url}/refresh"))
        .json(request)
        .send()
        .await?;
    let response = errors::check(response).await?;
    Ok(response.json().await?)
}
