use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use super::models::Conversation;
use crate::errors::AppResult;

// ---------- insert / delete ----------

/// Adds one conversation. Returns false if it already exists.
pub async fn insert_conversation(pool: &SqlitePool, c: &Conversation) -> AppResult<bool> {
    let res = sqlx::query(
        "INSERT INTO conversations
             (conversation_id, user_id, peer_id, last_seq, unread_count,
              last_message_at, chats_in_cache)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT DO NOTHING",
    )
    .bind(c.conversation_id)
    .bind(c.user_id)
    .bind(c.peer_id)
    .bind(c.last_seq)
    .bind(c.unread_count)
    .bind(c.last_message_at)
    .bind(c.chats_in_cache)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// Adds many conversations in one transaction. Returns how many were inserted.
pub async fn insert_conversations(pool: &SqlitePool, list: &[Conversation]) -> AppResult<u64> {
    let mut tx = pool.begin().await?;
    let mut inserted = 0;

    for c in list {
        let res = sqlx::query(
            "INSERT INTO conversations
                 (conversation_id, user_id, peer_id, last_seq, unread_count,
                  last_message_at, chats_in_cache)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT DO NOTHING",
        )
        .bind(c.conversation_id)
        .bind(c.user_id)
        .bind(c.peer_id)
        .bind(c.last_seq)
        .bind(c.unread_count)
        .bind(c.last_message_at)
        .bind(c.chats_in_cache)
        .execute(&mut *tx)
        .await?;
        inserted += res.rows_affected();
    }

    tx.commit().await?;
    Ok(inserted)
}

/// Deletes one or many conversations for a user. Returns how many were deleted.
pub async fn delete_conversations(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_ids: &[Uuid],
) -> AppResult<u64> {
    let mut tx = pool.begin().await?;
    let mut deleted = 0;

    for id in conversation_ids {
        let res = sqlx::query("DELETE FROM conversations WHERE user_id = ? AND conversation_id = ?")
            .bind(user_id)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        deleted += res.rows_affected();
    }

    tx.commit().await?;
    Ok(deleted)
}

// ---------- updates ----------

pub async fn update_last_seq(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
    last_seq: i64,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE conversations SET last_seq = ? WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(last_seq)
    .bind(user_id)
    .bind(conversation_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn update_unread_count(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
    unread_count: i64,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE conversations SET unread_count = ? WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(unread_count)
    .bind(user_id)
    .bind(conversation_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn update_last_message_at(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
    last_message_at: Option<DateTime<Utc>>,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE conversations SET last_message_at = ? WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(last_message_at)
    .bind(user_id)
    .bind(conversation_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn update_chats_in_cache(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
    chats_in_cache: i64,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE conversations SET chats_in_cache = ? WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(chats_in_cache)
    .bind(user_id)
    .bind(conversation_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

// ---------- NEW: combined updates used when a chat is stored ----------

/// A chat with `seq` was stored locally: move last_seq forward (never back) and,
/// if this is the newest chat, set last_message_at. Returns false if the
/// conversation does not exist locally.
pub async fn touch(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
    seq: i64,
    at: Option<DateTime<Utc>>,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE conversations
         SET last_message_at = CASE WHEN ?3 >= last_seq
                                    THEN COALESCE(?4, last_message_at)
                                    ELSE last_message_at END,
             last_seq = MAX(last_seq, ?3)
         WHERE user_id = ?1 AND conversation_id = ?2",
    )
    .bind(user_id)
    .bind(conversation_id)
    .bind(seq)
    .bind(at)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// unread_count += by
pub async fn add_unread(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
    by: i64,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE conversations SET unread_count = unread_count + ?
         WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(by)
    .bind(user_id)
    .bind(conversation_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// chats_in_cache = the real number of chats stored for this conversation.
pub async fn refresh_chats_in_cache(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE conversations
         SET chats_in_cache = (SELECT COUNT(*) FROM chats WHERE conversation_id = ?2)
         WHERE user_id = ?1 AND conversation_id = ?2",
    )
    .bind(user_id)
    .bind(conversation_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

// ---------- getters ----------

/// Conversation id for a user and peer, or None if they have no conversation yet.
pub async fn get_conversation_id(
    pool: &SqlitePool,
    user_id: Uuid,
    peer_id: Uuid,
) -> AppResult<Option<Uuid>> {
    let id = sqlx::query_scalar::<_, Uuid>(
        "SELECT conversation_id FROM conversations WHERE user_id = ? AND peer_id = ?",
    )
    .bind(user_id)
    .bind(peer_id)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

/// NEW: the other person in a conversation (needed to resend pending chats).
pub async fn get_peer_id(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<Option<Uuid>> {
    let id = sqlx::query_scalar::<_, Uuid>(
        "SELECT peer_id FROM conversations WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(user_id)
    .bind(conversation_id)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

/// NEW: every conversation of a user, most recent first, empty ones last.
pub async fn get_conversations(pool: &SqlitePool, user_id: Uuid) -> AppResult<Vec<Conversation>> {
    let rows = sqlx::query_as::<_, Conversation>(
        "SELECT conversation_id, user_id, peer_id, last_seq, unread_count,
                last_message_at, chats_in_cache
         FROM conversations
         WHERE user_id = ?
         ORDER BY last_message_at IS NULL, last_message_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Total unread count across all of a user's conversations.
pub async fn get_total_unread_count(pool: &SqlitePool, user_id: Uuid) -> AppResult<i64> {
    let total = sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(SUM(unread_count), 0) FROM conversations WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(total)
}

pub async fn get_last_seq(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<Option<i64>> {
    let v = sqlx::query_scalar::<_, i64>(
        "SELECT last_seq FROM conversations WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(user_id)
    .bind(conversation_id)
    .fetch_optional(pool)
    .await?;
    Ok(v)
}

pub async fn get_unread_count(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<Option<i64>> {
    let v = sqlx::query_scalar::<_, i64>(
        "SELECT unread_count FROM conversations WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(user_id)
    .bind(conversation_id)
    .fetch_optional(pool)
    .await?;
    Ok(v)
}

/// Outer None = no such conversation. Inner None = conversation has no messages yet.
pub async fn get_last_message_at(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<Option<Option<DateTime<Utc>>>> {
    let v = sqlx::query_scalar::<_, Option<DateTime<Utc>>>(
        "SELECT last_message_at FROM conversations WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(user_id)
    .bind(conversation_id)
    .fetch_optional(pool)
    .await?;
    Ok(v)
}

pub async fn get_chats_in_cache(
    pool: &SqlitePool,
    user_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<Option<i64>> {
    let v = sqlx::query_scalar::<_, i64>(
        "SELECT chats_in_cache FROM conversations WHERE user_id = ? AND conversation_id = ?",
    )
    .bind(user_id)
    .bind(conversation_id)
    .fetch_optional(pool)
    .await?;
    Ok(v)
}

// ---------- getters for every conversation of a user ----------

/// (conversation_id, last_seq) for each conversation. Handy for the startup sync request.
pub async fn get_all_last_seqs(pool: &SqlitePool, user_id: Uuid) -> AppResult<Vec<(Uuid, i64)>> {
    let rows = sqlx::query_as::<_, (Uuid, i64)>(
        "SELECT conversation_id, last_seq FROM conversations WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// (conversation_id, unread_count) for each conversation.
pub async fn get_all_unread_counts(pool: &SqlitePool, user_id: Uuid) -> AppResult<Vec<(Uuid, i64)>> {
    let rows = sqlx::query_as::<_, (Uuid, i64)>(
        "SELECT conversation_id, unread_count FROM conversations WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// (conversation_id, last_message_at) for each conversation, newest first.
pub async fn get_all_last_message_at(
    pool: &SqlitePool,
    user_id: Uuid,
) -> AppResult<Vec<(Uuid, Option<DateTime<Utc>>)>> {
    let rows = sqlx::query_as::<_, (Uuid, Option<DateTime<Utc>>)>(
        "SELECT conversation_id, last_message_at
         FROM conversations
         WHERE user_id = ?
         ORDER BY last_message_at IS NULL, last_message_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
