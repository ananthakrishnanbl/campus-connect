use serde::{Serialize};
use uuid::Uuid;

#[derive(Serialize)]
pub struct Tokens{
    pub access_tokens: String,
    pub refresh_tokens: String
}

#[derive(Serialize)]
pub struct User{
    pub id: Uuid,
    pub username: String,
    pub profile_pic: Option<String>,
    pub tokens: Tokens
}