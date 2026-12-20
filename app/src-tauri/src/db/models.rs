use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Deserialize, Serialize)]
pub struct Chat {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub seq: Option<i64>,
    pub body: String,
    pub sender_id: Uuid,
    pub status: String,
    pub created_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub read_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, sqlx::FromRow, Deserialize, Serialize)]
pub struct Conversation {
    pub conversation_id: Uuid,
    pub user_id: Uuid,
    pub peer_id: Uuid,
    pub last_seq: i64,
    pub unread_count: i64,
    pub last_message_at: Option<DateTime<Utc>>,
    pub chats_in_cache: i64,
}