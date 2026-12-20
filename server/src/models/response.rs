use serde::{Serialize};
use uuid::Uuid;
use crate::db::rows::SyncChatInfo;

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

#[derive(Serialize)]
pub struct SelfProfile{
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
    pub bio: Option<String>,
    pub gender: Option<String>,
    pub friend_count: i64
}

#[derive(Serialize)]
pub struct UserProfile{
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
    pub bio: Option<String>,
    pub gender: Option<String>,
    pub friend_count: i64
}

#[derive(Serialize)]
pub struct RequestSent{
    pub sender_id: Uuid,
    pub receiver_id: Uuid,
    pub status: String
}

#[derive(Serialize)]
pub struct RequestAccept {
    pub conversation_id: Uuid,
    pub friend_id: Uuid,
    pub status: String,
    pub name: String,
    pub username: String,
    pub profile_pic: Option<String>,
}

#[derive(Serialize)]
pub struct RequestDeclined {
    pub sender_id: Uuid,
    pub status: String,
}

#[derive(Serialize)]
pub struct SyncInfo{
    pub chat: Vec<SyncChatInfo>
}