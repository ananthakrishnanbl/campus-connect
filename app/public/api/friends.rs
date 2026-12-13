//! Friend requests, friends list, block and report.

use reqwest::Method;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{client, UserSummary};
use crate::{appstate::AppState, error::AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FriendRequest {
    pub id: Uuid,
    pub from: UserSummary,
    /// RFC 3339.
    pub created_at: String,
}

pub async fn send_request(state: &AppState, username: &str) -> AppResult<()> {
    let request = client::request(state, Method::POST, &["friends", "requests"])?
        .json(&serde_json::json!({ "username": username }));
    client::send(state, request).await?;
    Ok(())
}

/// Requests sent to me that are still pending.
pub async fn incoming_requests(state: &AppState) -> AppResult<Vec<FriendRequest>> {
    let request = client::request(state, Method::GET, &["friends", "requests"])?;
    client::json(client::send(state, request).await?).await
}

pub async fn accept_request(state: &AppState, id: Uuid) -> AppResult<()> {
    respond(state, id, "accept").await
}

pub async fn reject_request(state: &AppState, id: Uuid) -> AppResult<()> {
    respond(state, id, "reject").await
}

async fn respond(state: &AppState, id: Uuid, action: &str) -> AppResult<()> {
    let id = id.to_string();
    let request = client::request(state, Method::POST, &["friends", "requests", &id, action])?;
    client::send(state, request).await?;
    Ok(())
}

pub async fn list(state: &AppState) -> AppResult<Vec<UserSummary>> {
    let request = client::request(state, Method::GET, &["friends"])?;
    client::json(client::send(state, request).await?).await
}

pub async fn block(state: &AppState, username: &str) -> AppResult<()> {
    let request = client::request(state, Method::PUT, &["blocks", username])?;
    client::send(state, request).await?;
    Ok(())
}

pub async fn unblock(state: &AppState, username: &str) -> AppResult<()> {
    let request = client::request(state, Method::DELETE, &["blocks", username])?;
    client::send(state, request).await?;
    Ok(())
}

pub async fn report(state: &AppState, username: &str, reason: &str) -> AppResult<()> {
    let request = client::request(state, Method::POST, &["reports"])?
        .json(&serde_json::json!({ "username": username, "reason": reason }));
    client::send(state, request).await?;
    Ok(())
}
