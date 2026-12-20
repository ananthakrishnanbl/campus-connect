pub mod models;
pub mod chats;
pub mod conversations;

use sqlx::SqlitePool;

use crate::errors::AppResult;


pub async fn create_tables(pool: &SqlitePool) -> AppResult<()> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}