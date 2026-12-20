use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::client::ApiClient;
use crate::{appstate::User, errors::AppResult};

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

#[derive(Serialize, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
    pub user_id: Uuid,
}

pub async fn register(api: &ApiClient, request: &RegisterRequest) -> AppResult<User> {
    api.post("/register", None, request).await
}

pub async fn login(api: &ApiClient, request: &LoginRequest) -> AppResult<User> {
    api.post("/login", None, request).await
}

pub async fn refresh(api: &ApiClient, request: &RefreshRequest) -> AppResult<User> {
    api.post("/refresh", None, request).await
}
