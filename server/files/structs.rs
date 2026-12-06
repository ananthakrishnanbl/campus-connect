use sqlx::postgres::PgPool;
use chrono::{DateTime, Utc};

#[derive(Clone)]
pub struct AppState{
    pub pool: PgPool,
}

#[derive(sqlx::FromRow)]
pub struct User{
    pub userid: i64,
    pub username: String,
    pub email: String,
    password: String,
}

pub struct Credentials{
    pub username: Option<String>,
    pub email: Option<String>,
    pub password: String,
}

pub struct Tokens{
    pub access_tokens: String,
    pub refresh_tokens: String,
}

pub struct RefreshToken{
    pub user_id: i64,
    pub token: String,
    pub expires_at: DateTime<Utc>
}