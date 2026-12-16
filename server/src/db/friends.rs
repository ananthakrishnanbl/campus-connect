use sqlx::PgPool;
use uuid::Uuid;
use super::rows::{
    PendingRequestRow,
    FriendRequest,
    AcceptedRequestRow,
    FriendInfo
};

use crate::errors::{AppResult,AppError};


pub async fn friends(
    pool: &PgPool,
    user_id: Uuid,
    n1: i64,
    n2: i64,
) -> Result<Vec<FriendInfo>, sqlx::Error> {
    if n1 < 1 || n2 < n1 {
        return Ok(Vec::new());
    }

    sqlx::query_as::<_, FriendInfo>(
        "SELECT u.id AS friend_id, u.username, u.name, u.profile_pic
         FROM friends f
         JOIN users u ON u.id = f.friend_id
         WHERE f.user_id = $1
         ORDER BY u.username ASC, u.id ASC
         LIMIT $2 OFFSET $3",
    )
    .bind(user_id)
    .bind(n2 - n1 + 1) // limit: how many rows
    .bind(n1 - 1)      // offset: how many to skip
    .fetch_all(pool)
    .await
}


pub async fn friend_count(
    pool: &PgPool,
    id: Uuid
) -> AppResult<i64>{
    Ok(
    sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM friend_requests
        WHERE status = 'accepted'
        AND (sender_id = $1 OR receiver_id = $1)
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?
    )
}

pub async fn pending_requests(
    pool: &PgPool,
    me: Uuid,
    from: i64,
    to: i64,
) -> AppResult<Vec<PendingRequestRow>> {
    let from = from.max(0);
    let limit = to.saturating_sub(from).clamp(0, 50);
    Ok(
    sqlx::query_as::<_, PendingRequestRow>(
        r#"
        SELECT r.sender_id, u.username, u.name, u.profile_pic
        FROM friend_requests r
        JOIN users u ON u.id = r.sender_id
        WHERE r.receiver_id = $1
          AND r.status = 'pending'
          AND NOT EXISTS (
                SELECT 1 FROM blocked b
                WHERE (b.blocker_id = $1 AND b.blocked_id = r.sender_id)
                   OR (b.blocker_id = r.sender_id AND b.blocked_id = $1)
          )
        ORDER BY u.username
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(me)
    .bind(limit)
    .bind(from)
    .fetch_all(pool)
    .await?
    )
}

pub async fn send_request(
    pool: &PgPool,
    sender: Uuid,
    receiver: Uuid,
) -> AppResult<FriendRequest> {
    let is_blocked: bool = sqlx::query_scalar(
        r#"
        SELECT EXISTS (
            SELECT 1 FROM blocked
            WHERE blocker_id = $1 AND blocked_id = $2
        )
        "#,
    )
    .bind(receiver)
    .bind(sender)
    .fetch_one(pool)
    .await?;
    if is_blocked {
        return Err(AppError::Blocked);
    }
    let row: Option<FriendRequest> = sqlx::query_as::<_, FriendRequest>(
            r#"
        WITH upserted AS (
            INSERT INTO friend_requests (sender_id, receiver_id)
            VALUES ($1, $2)
            ON CONFLICT (sender_id, receiver_id) DO UPDATE
                SET status = 'pending', created_at = now()
                WHERE friend_requests.status IN ('rejected', 'cancelled')
            RETURNING sender_id, receiver_id, status
        )
        SELECT
            upserted.sender_id,
            upserted.receiver_id AS reciever_id,
            upserted.status,
            u.name AS sender_name,
            u.username AS sender_username,
            u.profile_pic AS sender_profile_pic
        FROM upserted
        JOIN users u ON u.id = upserted.sender_id
        "#,
    )
    .bind(sender)
    .bind(receiver)
    .fetch_optional(pool)
    .await?;

    row.ok_or(AppError::FriendRequestExists)
}

pub async fn accept_request(
    pool: &PgPool,
    me: Uuid,
    sender: Uuid,
) -> AppResult<AcceptedRequestRow> {
    let row = sqlx::query_as::<_, AcceptedRequestRow>(
        r#"
        WITH updated AS (
            UPDATE friend_requests
            SET status = 'accepted'
            WHERE sender_id = $1 AND receiver_id = $2 AND status = 'pending'
            RETURNING sender_id, receiver_id, status
        )
        SELECT
            updated.status,
            true AS just_accepted,
            s.id AS sender_id,
            s.name AS sender_name,
            s.username AS sender_username,
            s.profile_pic AS sender_profile_pic,
            a.id AS acceptor_id,
            a.name AS acceptor_name,
            a.username AS acceptor_username,
            a.profile_pic AS acceptor_profile_pic
        FROM updated
        JOIN users s ON s.id = updated.sender_id
        JOIN users a ON a.id = updated.receiver_id
        "#,
    )
    .bind(sender)
    .bind(me)
    .fetch_optional(pool)
    .await?;

    if let Some(r) = row {
        return Ok(r);
    }

    // Not pending any more. If it was already accepted (double tap), return that state.
    let row: Option<AcceptedRequestRow>=sqlx::query_as::<_, AcceptedRequestRow>(
        r#"
        SELECT
            r.status,
            s.id AS sender_id,
            s.name AS sender_name,
            s.username AS sender_username,
            s.profile_pic AS sender_profile_pic,
            a.id AS acceptor_id,
            a.name AS acceptor_name,
            a.username AS acceptor_username,
            a.profile_pic AS acceptor_profile_pic
        FROM friend_requests r
        JOIN users s ON s.id = r.sender_id
        JOIN users a ON a.id = r.receiver_id
        WHERE r.sender_id = $1 AND r.receiver_id = $2 AND r.status = 'accepted'
        "#,
    )
    .bind(sender)
    .bind(me)
    .fetch_optional(pool)
    .await?;
    row.ok_or(AppError::RequestNotPending)
}

pub async fn decline_request(
    pool: &PgPool,
    me: Uuid,
    sender: Uuid,
) -> AppResult<(Uuid, String)> {
    let row: Option<(Uuid, String)> = sqlx::query_as(
        r#"
        UPDATE friend_requests
        SET status = 'rejected'
        WHERE sender_id = $1 AND receiver_id = $2 AND status = 'pending'
        RETURNING sender_id, status
        "#,
    )
    .bind(sender)
    .bind(me)
    .fetch_optional(pool)
    .await?;

    if let Some(r) = row {
        return Ok(r);
    }

    // Already declined earlier: return the same result instead of an error.
    let current: Option<String> = sqlx::query_scalar(
        "SELECT status FROM friend_requests WHERE sender_id = $1 AND receiver_id = $2",
    )
    .bind(sender)
    .bind(me)
    .fetch_optional(pool)
    .await?;

    match current.as_deref() {
        Some("rejected") => Ok((sender, "rejected".to_string())),
        _ => Err(AppError::RequestNotPending),
    }
}