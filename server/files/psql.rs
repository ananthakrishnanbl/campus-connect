use sqlx::postgres::{PgPoolOptions,PgPool};
use crate::structs::{
    User,
    RefreshToken
};

pub async fn connect()->Result<PgPool,String>{
    let url = match std::env::var("DATABASE_URL") {
        Ok(url)=>url,
        _ => return Err("Error getting DATABASE_URL".into()),
    };

    match PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await{
            Ok(pool) => Ok(pool),
            Err(_)=>Err("Error creating Pool".into())
    }
}

pub async fn find_user(
    pool: &PgPool,
    username: Option<&str>,
    email: Option<&str>
) -> Result<User,String>{
    if let Some(username)=username{
        return match sqlx::query_as::<_,User>(
                "Select userid, username, email, password FROM  users where username=$1",
            )
            .bind(username)
            .fetch_optional(pool)
            .await{
                Ok(Some(user))=> Ok(user),
                Ok(None)=> Err("User Not Found".into()),
                Err(_)=> Err("ERROR FETCHING USER".into()),
            };
    }
    if let Some(email)=email{
        return match sqlx::query_as::<_,User>(
                "Select userid, username, email, password FROM  users where email=$1",
            )
            .bind(email)
            .fetch_optional(pool)
            .await{
                Ok(Some(user))=> Ok(user),
                Ok(None)=> Err("User Not Found".into()),
                Err(_)=> Err("ERROR FETCHING USER".into()),
            };
    }
    Err("Email or Username is Required".into())
}

pub async fn add_user(
    pool: &PgPool,
    username: &str,
    password: &str,
    email: &str,
)-> Result<User,String>{
    match sqlx::query_as::<_,User>(
        "INSERT INTO users (username, email, password)
         VALUES ($1, $2, $3)
         RETURNING userid, username, email, password",
    )
    .bind(username)
    .bind(email)
    .bind(password)
    .fetch_one(pool)
    .await{
        Ok(user)=> Ok(user),
        Err(_)=>Err("Error Adding User".into()),
    }
}

pub async fn username_exists(
    pool: &PgPool,
    username: &str,
)->Result<bool,String>{
    match sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM users WHERE username = $1)",
    )
    .bind(username)
    .fetch_one(pool)
    .await{
        Ok(b)=> Ok(b),
        Err(_)=> Err("Error".into()),
    }
}

pub async fn email_exists(
    pool: &PgPool,
    email: &str,
)->Result<bool,String>{
    match sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)",
    )
    .bind(email)
    .fetch_one(pool)
    .await{
        Ok(b)=> Ok(b),
        Err(_)=> Err("Error".into()),
    }
}

pub async fn find_token(
    token: String,
    user_id: i64,
)->Option<RefreshToken>{
    None
}