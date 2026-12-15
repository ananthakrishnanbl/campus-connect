use sqlx::postgres::PgPool;
use uuid::Uuid;
use std::time::Duration;
use chrono::{DateTime, Utc};
use super::rows::UserTokenRow;
use super::{AppResult,AppError};

pub async fn get_token_info(
    pool: &PgPool,
    token: &str
) -> AppResult<Option<UserTokenRow>>{
    let token_row=sqlx::query_as::<_,UserTokenRow>(
        "Select * FROM  user_tokens where refresh_token=$1"
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;
    Ok(token_row)
}

pub async fn add_token_info(
    pool: &PgPool,
    token: &str,
    exp: Duration,
    id: Uuid
) -> AppResult<UserTokenRow>{
    let now:DateTime<Utc>=Utc::now();
    let exp=now + exp;
    let token_info=sqlx::query_as::<_,UserTokenRow>(
        "INSERT INTO user_tokens (refresh_token, user_id, expires_at, created_at)
         VALUES ($1, $2, $3, $4)
         RETURNING *",
    )
    .bind(token)
    .bind(id)
    .bind(exp)
    .bind(now)
    .fetch_one(pool)
    .await?;
    Ok(token_info)
}

pub async fn cycle_token(
    pool: &PgPool,
    old_token: &str,
    new_token: &str,
    exp: Duration
) -> AppResult<UserTokenRow>{
    let mut tx = pool.begin().await?;

    let user_id: Uuid = sqlx::query_scalar(
        "DELETE FROM user_tokens WHERE refresh_token = $1 AND expires_at > now() RETURNING user_id",
    )
    .bind(old_token)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::InvalidToken)?;

    let now:DateTime<Utc>=Utc::now();
    let exp=now+exp;
    let token_info=sqlx::query_as::<_,UserTokenRow>(
        "INSERT INTO user_tokens (refresh_token, user_id, expires_at, created_at)
         VALUES ($1, $2, $3, $4)
         RETURNING *",
    )
    .bind(new_token)
    .bind(user_id)
    .bind(exp)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(token_info)
}

pub async fn remove_token(
    pool: &PgPool,
    old_token: &str
) -> AppResult<Uuid>{
    
    let user_id: Uuid = sqlx::query_scalar(
        "DELETE FROM user_tokens WHERE refresh_token = $1 AND expires_at > now() RETURNING user_id",
    )
    .bind(old_token)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::InvalidToken)?;

    Ok(user_id)
}

