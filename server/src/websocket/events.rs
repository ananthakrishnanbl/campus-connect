use uuid::Uuid;
use serde::{Serialize,Deserialize};
use crate::db::rows::Chat;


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
        conversation_id: Uuid,
        friend_id: Uuid,
        username: String,
        name: String,
        profile_pic: Option<String>,
        friends_count: i64
    },
    ChatSent{
        chat_id: Uuid,
        sender_id: Uuid,
        reciever_id: Uuid,
        message: String,
    },
    ChatRecieved{
        chat: Chat
    },
    ChatSuccess{
        chat_id: Uuid,
        chat: Chat
    },
    ChatError{
        chat_id: Uuid,
    },
    Typing{
        id: Uuid
    },
}