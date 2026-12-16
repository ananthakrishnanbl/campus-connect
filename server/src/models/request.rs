use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;
use crate::errors::{ AppError, AppResult };
use crate::db::users::{ username_taken, email_exists };

#[derive(Deserialize)]
pub struct RegisterUser{
    pub username: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub bio: Option<String>,
    pub profile_pic: Option<String>,
    pub gender: Option<String>
}

impl RegisterUser{
    pub fn validate(&self)->AppResult<()>{
        if !self.email.contains('@') {
            return Err(AppError::Validation("Not valid email".to_string()));
        }
        if self.username.len() < 3{
            return Err(AppError::Validation("username must be at least 3 characetrs".to_string()));
        }
        if self.username.len() > 30{
            return Err(AppError::Validation("username must not be more than 30 characetrs".to_string()));
        }
        if !self.username.chars().all(|c| c.is_ascii_lowercase() || c == '_'){
            return Err(AppError::Validation("username should not contain digits, space and special characters".to_string()));
        }
        if self.password.len() < 8 {
            return Err(AppError::Validation("password must be at least 8 characters long".to_string()));
        }
        Ok(())
    }

    pub async fn isunique(&self, pool: &PgPool) -> AppResult<()>{
        if email_exists(pool, &self.email).await? {
            Err(AppError::EmailTaken)
        }
        else if username_taken(pool, &self.username).await? {
            Err(AppError::UsernameTaken)
        }
        else{
            Ok(())
        }
    }
}

#[derive(Deserialize)]
pub struct LoginUser{
    pub username: Option<String>,
    pub email: Option<String>,
    pub password: String,
}
pub enum LoginType{
    Email(String),
    UserName(String)
}

impl LoginUser{
    pub fn validate(&self)->AppResult<LoginType>{
        if self.password.len() > 128 {
            return Err(AppError::Validation("password is too long".to_string()));
        }
        else if self.password.len() < 8 {
            return Err(AppError::Validation("password must be at least 8 characters long".to_string()));
        }
        
        let username = self.username.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let email = self.email.as_deref().map(str::trim).filter(|s| !s.is_empty());

        match (username, email){
            (Some(_),Some(_))=> Err(AppError::Validation("Provide either email or username, not both".to_string())),
            (None,None)=> Err(AppError::Validation("Provide either email or username".to_string())),
            (Some(username),None)=> Ok(LoginType::UserName(username.to_string())),
            (None, Some(email))=>Ok(LoginType::Email(email.to_string()))
        }
    }
}

#[derive(Deserialize)]
pub struct RefreshRequest{
    pub refresh_token: String,
    pub user_id: Uuid,
}

#[derive(Deserialize)]
pub struct SyncRequest{
    pub sync_seq: i64
}
