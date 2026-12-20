use serde::{Serialize,Deserialize};
use uuid::Uuid;
use chrono::{DateTime,Utc};

#[derive(sqlx::FromRow)]
pub struct UserRow{
    pub id: Uuid,
    pub username: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub bio: Option<String>,
    pub profile_pic: Option<String>,
    pub gender: Option<String>,
}

#[derive(sqlx::FromRow)]
pub struct UserTokenRow{
    pub refresh_token: String,
    pub user_id: Uuid,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>
}

#[derive(sqlx::FromRow,Serialize)]
pub struct UserSearchRow{
    pub id: Uuid,
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
    pub relationship: String,
}

#[derive(sqlx::FromRow,Serialize)]
pub struct PendingRequestRow {
    pub sender_id: uuid::Uuid,
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
}

#[derive(sqlx::FromRow)]
pub struct FriendRequest{
    pub sender_id: Uuid,
    pub reciever_id: Uuid,
    pub status: String,
    pub sender_name: String,
    pub sender_username: String,
    pub sender_profile_pic: Option<String>
}

#[derive(sqlx::FromRow)]
pub struct AcceptedRequestRow {
    pub status: String,
    pub sender_id: Uuid,
    pub sender_name: String,
    pub sender_username: String,
    pub sender_profile_pic: Option<String>,
    pub acceptor_id: Uuid,
    pub acceptor_name: String,
    pub acceptor_username: String,
    pub acceptor_profile_pic: Option<String>,
}

#[derive(sqlx::FromRow,Serialize,Deserialize,Clone)]
pub struct Chat {
    pub id: Uuid,
    pub seq: i64,
    pub conversation_id: Uuid,
    pub sender_id: Uuid,
    pub body: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub read_at: Option<DateTime<Utc>>,
}


#[derive(sqlx::FromRow,Serialize)]
pub struct FriendInfo {
    pub friend_id: Uuid,
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
}

#[derive(sqlx::FromRow)]
pub struct Conversation {
    pub conversation_id: Uuid,
    pub user_id: Uuid,
    pub peer_id: Uuid,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct SyncChatInfo{
    pub conversation_id: Uuid,
    pub user_id: Uuid,
    pub peer_id: Uuid,
    pub unread_count: i64,
    pub last_messaged_at: DateTime<Utc>,
    pub undelivered_count: i64,
}
