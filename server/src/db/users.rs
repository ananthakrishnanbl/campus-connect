use sqlx::postgres::PgPool;
use uuid::Uuid;
use super::rows::{
    UserRow,
    UserSearchRow
};
use super::AppResult;

pub async fn get_user_by_id(
    pool: &PgPool,
    id: Uuid
) -> AppResult<Option<UserRow>>{
    let user=sqlx::query_as::<_,UserRow>(
        "Select * FROM  users where id=$1"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(user)
}

pub async fn get_user_by_username(
    pool: &PgPool,
    username: &str
)->AppResult<Option<UserRow>>{
    let user=sqlx::query_as::<_,UserRow>(
        "Select * FROM  users where username=$1"
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;
    Ok(user)
}

pub async fn get_user_by_email(
    pool: &PgPool,
    email: &str
)->AppResult<Option<UserRow>>{
    let user=sqlx::query_as::<_,UserRow>(
        "Select * FROM  users where email=$1"
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;
    Ok(user)
}

pub async fn username_taken(
    pool: &PgPool,
    username: &str
) -> AppResult<bool> {
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users WHERE username = $1)"
    )
    .bind(username)
    .fetch_one(pool)
    .await?;
    Ok(taken)
}

pub async fn email_exists(
    pool: &PgPool,
    email: &str
) -> AppResult<bool> {
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users WHERE email = $1)"
    )
    .bind(email)
    .fetch_one(pool)
    .await?;
    Ok(taken)
}

pub async fn add_user(
    pool: &PgPool,
    username: &str,
    name: &str,
    email: &str,
    password: &str,
    bio: Option<String>,
    profile_pic: Option<String>,
    gender: Option<String>
) -> AppResult<UserRow>{
    let user=sqlx::query_as::<_,UserRow>(
        "INSERT INTO users (username, name, email, password, bio, profile_pic, gender)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING *",
    )
    .bind(username)
    .bind(name)
    .bind(email)
    .bind(password)
    .bind(bio)
    .bind(profile_pic)
    .bind(gender)
    .fetch_one(pool)
    .await?;
    Ok(user)
} 


fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}


pub async fn search(
    pool: &PgPool,
    pattern: &str,
    me: Uuid,
    from: i64,
    to: i64
) -> AppResult<Vec<UserSearchRow>> {
    let pattern=pattern.trim();
    let from=from.max(0);
    let limit = to.saturating_sub(from).clamp(0, 50);
    if pattern.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let pattern = format!("%{}%", escape_like(pattern));
    let result=sqlx::query_as::<_, UserSearchRow>(
        r#"
            SELECT
                s.id,
                s.username,
                s.name,
                s.profile_pic,
                CASE s.rel_rank
                    WHEN 0 THEN 'friend'
                    WHEN 1 THEN 'request_sent'
                    WHEN 2 THEN 'request_received'
                    ELSE 'unknown'
                END AS relationship
            FROM (
                SELECT
                    u.id,
                    u.username,
                    u.name,
                    u.profile_pic,
                    CASE
                        WHEN EXISTS (
                            SELECT 1 FROM friend_requests r
                            WHERE r.status = 'accepted'
                            AND ((r.sender_id = $1 AND r.receiver_id = u.id)
                                OR (r.sender_id = u.id AND r.receiver_id = $1))
                        ) THEN 0
                        WHEN EXISTS (
                            SELECT 1 FROM friend_requests r
                            WHERE r.sender_id = $1 AND r.receiver_id = u.id
                            AND r.status = 'pending'
                        ) THEN 1
                        WHEN EXISTS (
                            SELECT 1 FROM friend_requests r
                            WHERE r.sender_id = u.id AND r.receiver_id = $1
                            AND r.status = 'pending'
                        ) THEN 2
                        ELSE 3
                    END AS rel_rank
                FROM users u
                WHERE u.id <> $1
                AND (u.username ILIKE $2 OR u.name ILIKE $2)
                AND NOT EXISTS (
                        SELECT 1 FROM blocked b
                        WHERE (b.blocker_id = $1 AND b.blocked_id = u.id)
                        OR (b.blocker_id = u.id AND b.blocked_id = $1)
                )
            ) s
            ORDER BY s.rel_rank, s.username, s.id
            LIMIT $3 OFFSET $4
            "#,
    )
    .bind(me)        // $1
    .bind(pattern)   // $2
    .bind(limit)     // $3
    .bind(from)      // $4
    .fetch_all(pool)
    .await?;
    Ok(result)
}