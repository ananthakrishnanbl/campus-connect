//! Chat list and history. Live messages go over the WebSocket, not through here.

use reqwest::Method;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{client, UserSummary};
use crate::{appstate::AppState, error::AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: Uuid,
    pub sender_id: Uuid,
    pub recipient_id: Uuid,
    pub body: String,
    /// RFC 3339, as are the two below.
    pub sent_at: String,
    pub delivered_at: Option<String>,
    pub read_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSummary {
    pub user: UserSummary,
    pub last_message: Option<Message>,
    pub unread_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessagePage {
    /// Newest first.
    pub messages: Vec<Message>,
    pub has_more: bool,
}

pub async fn chats(state: &AppState) -> AppResult<Vec<ChatSummary>> {
    let request = client::request(state, Method::GET, &["chats"])?;
    client::json(client::send(state, request).await?).await
}

/// Pass the oldest message id you have as `before` to load the next page.
pub async fn history(
    state: &AppState,
    username: &str,
    before: Option<Uuid>,
    limit: u32,
) -> AppResult<MessagePage> {
    let mut request = client::request(state, Method::GET, &["chats", username, "messages"])?
        .query(&[("limit", limit)]);
    if let Some(before) = before {
        request = request.query(&[("before", before.to_string())]);
    }
    client::json(client::send(state, request).await?).await
}
