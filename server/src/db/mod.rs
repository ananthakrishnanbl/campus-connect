pub mod rows;
pub mod users;
pub mod user_tokens;
pub mod friends;
pub mod chats;

use sqlx::postgres::{PgPoolOptions,PgPool};
use crate::errors::{AppResult,AppError};

pub async fn init(pool: &PgPool)->AppResult<()>{
    sqlx::migrate!().run(pool).await
    .map_err(|e| AppError::Internal(format!("{e}")))?;
    Ok(())
}

pub async fn connect(url: &str)->AppResult<PgPool>{
    Ok(
    PgPoolOptions::new()
    .max_connections(10)
    .connect(url)
    .await?
    )
}