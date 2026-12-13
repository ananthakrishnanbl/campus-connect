//! My profile and other users' profiles.

use reqwest::{
    multipart::{Form, Part},
    Method,
};
use serde::{Deserialize, Serialize};

use super::client;
use crate::{appstate::AppState, error::AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
    pub bio: Option<String>,
    pub gender: Option<String>,
}

/// Fields left as `None` are not changed.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct UpdateProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
}

pub async fn my_profile(state: &AppState) -> AppResult<UserProfile> {
    let request = client::request(state, Method::GET, &["profile", "me"])?;
    client::json(client::send(state, request).await?).await
}

pub async fn update_my_profile(state: &AppState, body: &UpdateProfile) -> AppResult<UserProfile> {
    let request = client::request(state, Method::PATCH, &["profile", "me"])?.json(body);
    client::json(client::send(state, request).await?).await
}

pub async fn upload_picture(
    state: &AppState,
    bytes: Vec<u8>,
    file_name: String,
    mime: &str,
) -> AppResult<UserProfile> {
    let part = Part::bytes(bytes).file_name(file_name).mime_str(mime)?;
    let request = client::request(state, Method::PUT, &["profile", "me", "picture"])?
        .multipart(Form::new().part("picture", part));
    client::json(client::send(state, request).await?).await
}

pub async fn profile(state: &AppState, username: &str) -> AppResult<UserProfile> {
    let request = client::request(state, Method::GET, &["profile", username])?;
    client::json(client::send(state, request).await?).await
}
