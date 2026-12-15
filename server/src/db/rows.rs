use serde::Serialize;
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
    pub just_accepted: bool,
    pub sender_id: Uuid,
    pub sender_name: String,
    pub sender_username: String,
    pub sender_profile_pic: Option<String>,
    pub acceptor_id: Uuid,
    pub acceptor_name: String,
    pub acceptor_username: String,
    pub acceptor_profile_pic: Option<String>,
}



