use uuid::Uuid;
use serde::{Serialize,Deserialize};


#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum WebSocketEvent{
    FriendRequest{
        sender_id: uuid::Uuid,
        username: String,
        name: String,
        profile_pic: Option<String>,
    },
    AcceptedFriendRequest{
        friend_id: Uuid,
        username: String,
        name: String,
        profile_pic: Option<String>,
        friends_count: i64
    },
    Chat{
        sender_id: Uuid,
        reciever_id: Uuid,
        message: String,
    },
    Typing{
        id: Uuid
    }
}