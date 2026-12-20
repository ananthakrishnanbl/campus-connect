use sqlx::SqlitePool;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use super::models::Chat;
use crate::errors::AppResult;

// ---------- insert ----------

/// Inserts one chat. Returns false if a chat with the same id already exists.
pub async fn insert_chat(pool: &SqlitePool, chat: &Chat) -> AppResult<bool> {
    let res = sqlx::query(
        "INSERT INTO chats
             (id, conversation_id, seq, body, sender_id, status,
              created_at, delivered_at, read_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO NOTHING",
    )
    .bind(chat.id)
    .bind(chat.conversation_id)
    .bind(chat.seq)
    .bind(&chat.body)
    .bind(chat.sender_id)
    .bind(&chat.status)
    .bind(chat.created_at)
    .bind(chat.delivered_at)
    .bind(chat.read_at)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// Inserts many chats in one transaction. Returns how many were inserted.
pub async fn insert_chats(pool: &SqlitePool, chats: &[Chat]) -> AppResult<u64> {
    let mut tx = pool.begin().await?;
    let mut inserted = 0;

    for chat in chats {
        let res = sqlx::query(
            "INSERT INTO chats
                 (id, conversation_id, seq, body, sender_id, status,
                  created_at, delivered_at, read_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO NOTHING",
        )
        .bind(chat.id)
        .bind(chat.conversation_id)
        .bind(chat.seq)
        .bind(&chat.body)
        .bind(chat.sender_id)
        .bind(&chat.status)
        .bind(chat.created_at)
        .bind(chat.delivered_at)
        .bind(chat.read_at)
        .execute(&mut *tx)
        .await?;
        inserted += res.rows_affected();
    }

    tx.commit().await?;
    Ok(inserted)
}

// ---------- loading ----------

/// Loads a page of chats across all conversations, latest first.
/// offset 0, limit 10 gives the 10 newest; offset 10, limit 10 gives the next 10.
/// If fewer exist, you just get fewer.
pub async fn get_chats_page(pool: &SqlitePool, offset: i64, limit: i64) -> AppResult<Vec<Chat>> {
    if limit < 1 || offset < 0 {
        return Ok(Vec::new());
    }

    let chats = sqlx::query_as::<_, Chat>(
        "SELECT id, conversation_id, seq, body, sender_id, status,
                created_at, delivered_at, read_at
         FROM chats
         ORDER BY (seq IS NULL) DESC, seq DESC
         LIMIT ?1 OFFSET ?2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;
    Ok(chats)
}

/// Loads a page of one conversation. The page is picked from the newest end
/// (offset 0 = newest messages) and returned oldest first, ready to display.
pub async fn get_conversation_chats_page(
    pool: &SqlitePool,
    conversation_id: Uuid,
    offset: i64,
    limit: i64,
) -> AppResult<Vec<Chat>> {
    if limit < 1 || offset < 0 {
        return Ok(Vec::new());
    }

    let mut chats = sqlx::query_as::<_, Chat>(
        "SELECT id, conversation_id, seq, body, sender_id, status,
                created_at, delivered_at, read_at
         FROM chats
         WHERE conversation_id = ?1
         ORDER BY (seq IS NULL) DESC, seq DESC
         LIMIT ?2 OFFSET ?3",
    )
    .bind(conversation_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    chats.reverse();
    Ok(chats)
}

/// Returns all pending chats, oldest first (the order they should be sent).
pub async fn get_pending_chats(pool: &SqlitePool) -> AppResult<Vec<Chat>> {
    let chats = sqlx::query_as::<_, Chat>(
        "SELECT id, conversation_id, seq, body, sender_id, status,
                created_at, delivered_at, read_at
         FROM chats
         WHERE status = 'pending'
         ORDER BY created_at ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(chats)
}

// ---------- updates by message id ----------

pub async fn update_seq(pool: &SqlitePool, id: Uuid, seq: Option<i64>) -> AppResult<bool> {
    let res = sqlx::query("UPDATE chats SET seq = ? WHERE id = ?")
        .bind(seq)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn update_created_at(
    pool: &SqlitePool,
    id: Uuid,
    created_at: Option<DateTime<Utc>>,
) -> AppResult<bool> {
    let res = sqlx::query("UPDATE chats SET created_at = ? WHERE id = ?")
        .bind(created_at)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn update_delivered_at(
    pool: &SqlitePool,
    id: Uuid,
    delivered_at: Option<DateTime<Utc>>,
) -> AppResult<bool> {
    let res = sqlx::query("UPDATE chats SET delivered_at = ? WHERE id = ?")
        .bind(delivered_at)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn update_read_at(
    pool: &SqlitePool,
    id: Uuid,
    read_at: Option<DateTime<Utc>>,
) -> AppResult<bool> {
    let res = sqlx::query("UPDATE chats SET read_at = ? WHERE id = ?")
        .bind(read_at)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() == 1)
}

/// status must be one of: pending, sent, delivered, read, failed
/// (anything else fails the CHECK constraint).
pub async fn update_status(pool: &SqlitePool, id: Uuid, status: &str) -> AppResult<bool> {
    let res = sqlx::query("UPDATE chats SET status = ? WHERE id = ?")
        .bind(status)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() == 1)
}

/// NEW: the server acknowledged the chat. Sets seq and the server time in one
/// statement, and moves pending/failed to 'sent' (a later 'delivered'/'read' is kept).
pub async fn mark_sent(
    pool: &SqlitePool,
    id: Uuid,
    seq: Option<i64>,
    created_at: Option<DateTime<Utc>>,
) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE chats
         SET seq = ?,
             created_at = COALESCE(?, created_at),
             status = CASE WHEN status IN ('pending', 'failed') THEN 'sent' ELSE status END
         WHERE id = ?",
    )
    .bind(seq)
    .bind(created_at)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

// ---------- trimming ----------

/// Keeps only the latest `limit` chats (by seq) of a conversation and deletes
/// the older ones. Chats with no seq (pending, failed) are never deleted.
/// Returns how many were deleted.
pub async fn delete_chats_beyond_limit(
    pool: &SqlitePool,
    conversation_id: Uuid,
    limit: i64,
) -> AppResult<u64> {
    let res = sqlx::query(
        "DELETE FROM chats
         WHERE conversation_id = ?1
           AND seq IS NOT NULL
           AND id NOT IN (
               SELECT id FROM chats
               WHERE conversation_id = ?1 AND seq IS NOT NULL
               ORDER BY seq DESC
               LIMIT ?2
           )",
    )
    .bind(conversation_id)
    .bind(limit)
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}
