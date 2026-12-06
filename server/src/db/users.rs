use sqlx::postgres::PgPool;
use uuid::Uuid;
use super::rows::UserRow;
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