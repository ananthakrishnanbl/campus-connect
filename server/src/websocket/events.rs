use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::rows::Chat;

/// App -> server. No sender_id: the server uses the id of the authenticated socket.
#[derive(Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ClientEvent {
    SendChat {
        chat_id: Uuid,
        receiver_id: Uuid,
        body: String,
    },
    Typing {
        receiver_id: Uuid,
    },
}

/// Server -> app. Must match the app's `ServerEvent`.
#[derive(Serialize, Clone)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ServerEvent {
    FriendRequest {
        sender_id: Uuid,
        username: String,
        name: String,
        profile_pic: Option<String>,
    },
    FriendRequestAccepted {
        conversation_id: Uuid,
        friend_id: Uuid,
        username: String,
        name: String,
        profile_pic: Option<String>,
        friends_count: i64,
    },
    ChatReceived { chat: Chat },
    ChatAck { chat_id: Uuid, chat: Chat },
    ChatFailed { chat_id: Uuid },
    Typing { sender_id: Uuid },
}