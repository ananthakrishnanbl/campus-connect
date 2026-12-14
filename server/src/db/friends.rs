use sqlx::PgPool;
use uuid::Uuid;
use super::rows::PendingRequestRow;

use crate::errors::AppResult;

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