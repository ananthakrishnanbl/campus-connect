use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppResult;

use super::rows::{
    Chat,
    Conversation,
    SyncChatInfo,
};

pub async fn get_user_conversation_ids(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Vec<Uuid>> {
    Ok(
        sqlx::query_scalar::<_, Uuid>(
            "SELECT conversation_id
            FROM conversations
            WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?
    )
}

pub async fn get_conversation_id(
    pool: &PgPool,
    user_id: Uuid,
    peer_id: Uuid,
) -> AppResult<Option<Uuid>> {
    Ok(
    sqlx::query_scalar::<_, Uuid>(
        "SELECT conversation_id
         FROM conversations
         WHERE user_id = $1 AND peer_id = $2",
    )
    .bind(user_id)
    .bind(peer_id)
    .fetch_optional(pool)
    .await?
    )
}

pub async fn get_chats_after_seq(
    pool: &PgPool,
    conversation_id: Uuid,
    after_seq: i64,
) -> AppResult<Vec<Chat>> {
    Ok(
    sqlx::query_as::<_, Chat>(
        "SELECT id, seq, conversation_id, sender_id, body, status,
                created_at, delivered_at, read_at
         FROM chats
         WHERE conversation_id = $1 AND seq > $2
         ORDER BY seq ASC",
    )
    .bind(conversation_id)
    .bind(after_seq)
    .fetch_all(pool)
    .await?
    )
}

pub async fn get_chats_after_seq_for_conversations(
    pool: &PgPool,
    conversation_ids: &[Uuid],
    after_seq: i64,
) -> Result<Vec<Chat>, sqlx::Error> {
    sqlx::query_as::<_, Chat>(
        "SELECT id, seq, conversation_id, sender_id, body, status,
                created_at, delivered_at, read_at
         FROM chats
         WHERE conversation_id = ANY($1) AND seq > $2
         ORDER BY seq ASC
         LIMIT 500",
    )
    .bind(conversation_ids)
    .bind(after_seq)
    .fetch_all(pool)
    .await
}

pub async fn get_chats_before_seq(
    pool: &PgPool,
    conversation_id: Uuid,
    seq: i64,
    n: i64,
) -> Result<Vec<Chat>, sqlx::Error> {
    if n < 1 {
        return Ok(Vec::new());
    }

    let mut chats = sqlx::query_as::<_, Chat>(
        "SELECT id, seq, conversation_id, sender_id, body, status,
                created_at, delivered_at, read_at
         FROM chats
         WHERE conversation_id = $1
           AND seq < $2
         ORDER BY seq DESC
         LIMIT $3",
    )
    .bind(conversation_id)
    .bind(seq)
    .bind(n)
    .fetch_all(pool)
    .await?;

    chats.reverse(); // oldest-first within this batch
    Ok(chats)
}

pub async fn insert_chat(
    pool: &PgPool,
    id: Uuid,               // client-generated UUID
    conversation_id: Uuid,
    sender_id: Uuid,
    body: &str,
) -> AppResult<Chat> {
    // Try to insert. If this id already exists, do nothing.
    let inserted = sqlx::query_as::<_, Chat>(
        "INSERT INTO chats (id, conversation_id, sender_id, body)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (id) DO NOTHING
         RETURNING id, seq, conversation_id, sender_id, body, status,
                   created_at, delivered_at, read_at",
    )
    .bind(id)
    .bind(conversation_id)
    .bind(sender_id)
    .bind(body)
    .fetch_optional(pool)
    .await?;

    if let Some(chat) = inserted {
        return Ok(chat);
    }

    // Conflict: the message already exists (a retry), so return the original.
    Ok(
    sqlx::query_as::<_, Chat>(
        "SELECT id, seq, conversation_id, sender_id, body, status,
                created_at, delivered_at, read_at
         FROM chats
         WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await?
    )
}

pub async fn is_participant(
    pool: &PgPool,
    conversation_id: Uuid,
    user_id: Uuid,
) -> AppResult<bool> {
    Ok(
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (
            SELECT 1 FROM conversations
            WHERE conversation_id = $1 AND user_id = $2
         )",
    )
    .bind(conversation_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?
    )
}

pub async fn create_conversation(
    pool: &PgPool,
    user_id: Uuid,
    peer_id: Uuid,
) -> AppResult<Conversation> {
    let new_id = Uuid::new_v4();

    let rows = sqlx::query_as::<_, Conversation>(
        "INSERT INTO conversations (conversation_id, user_id, peer_id)
         VALUES ($1, $2, $3), ($1, $3, $2)
         ON CONFLICT (user_id, peer_id) DO NOTHING
         RETURNING conversation_id, user_id, peer_id",
    )
    .bind(new_id)
    .bind(user_id)
    .bind(peer_id)
    .fetch_all(pool)
    .await?;

    // Inserted: pick the row that belongs to the caller.
    if let Some(row) = rows.into_iter().find(|r| r.user_id == user_id) {
        return Ok(row);
    }

    // Conflict: the conversation already exists, so fetch it.
    Ok(
        sqlx::query_as::<_, Conversation>(
            "SELECT conversation_id, user_id, peer_id
            FROM conversations
            WHERE user_id = $1 AND peer_id = $2",
        )
        .bind(user_id)
        .bind(peer_id)
        .fetch_one(pool)
        .await?
    )
}

/// One row per conversation of `user_id` that has at least one message with
/// `seq > after_seq`. Counts are totals (not limited to `after_seq`) and only
/// include messages sent by the peer. Conversations with no messages are
/// skipped. Most recently active conversation first.
pub async fn get_sync_chat_info(
    pool: &PgPool,
    user_id: Uuid,
    after_seq: i64,
) -> AppResult<Vec<SyncChatInfo>> {
    Ok(
    sqlx::query_as::<_, SyncChatInfo>(
        "SELECT
             c.conversation_id,
             c.user_id,
             c.peer_id,
             COUNT(*) FILTER (
                 WHERE ch.sender_id = c.peer_id AND ch.read_at IS NULL
             ) AS unread_count,
             MAX(ch.created_at) AS last_messaged_at,
             COUNT(*) FILTER (
                 WHERE ch.sender_id = c.peer_id AND ch.delivered_at IS NULL
             ) AS undelivered_count
         FROM conversations c
         JOIN chats ch ON ch.conversation_id = c.conversation_id
         WHERE c.user_id = $1
         GROUP BY c.conversation_id, c.user_id, c.peer_id
         HAVING MAX(ch.seq) > $2
         ORDER BY last_messaged_at DESC",
    )
    .bind(user_id)
    .bind(after_seq)
    .fetch_all(pool)
    .await?
    )
}