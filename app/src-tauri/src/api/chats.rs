use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::client::ApiClient;
use crate::{db::models::Chat, errors::AppResult};

/// Mirrors the backend's `SyncChatInfo`.
#[derive(Debug, Clone, Deserialize)]
pub struct SyncChatInfo {
    pub conversation_id: Uuid,
    pub user_id: Uuid,
    pub peer_id: Uuid,
    pub unread_count: i64,
    pub undelivered_count: i64,
    pub last_messaged_at: DateTime<Utc>,
    /// Newest seq in the conversation on the server.
    pub last_seq: i64,
}

#[derive(Debug, Deserialize)]
pub struct SyncInfo {
    pub chat: Vec<SyncChatInfo>,
}

/// GET /sync?sync_seq=N   (N = 0 returns a summary of every conversation)
pub async fn sync(api: &ApiClient, token: &str, sync_seq: i64) -> AppResult<SyncInfo> {
    api.get("/sync", Some(token), &[("sync_seq", sync_seq)]).await
}

/// GET /conversations/{id}/chats?after_seq=N&limit=L
/// The newest `limit` chats with seq > after_seq, oldest first.
pub async fn fetch_chats_after(
    api: &ApiClient,
    token: &str,
    conversation_id: Uuid,
    after_seq: i64,
    limit: i64,
) -> AppResult<Vec<Chat>> {
    api.get(
        &format!("/conversations/{conversation_id}/chats"),
        Some(token),
        &[("after_seq", after_seq), ("limit", limit)],
    )
    .await
}
