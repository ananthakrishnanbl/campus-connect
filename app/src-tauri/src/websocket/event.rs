use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::models::Chat;

/// App -> server. The server knows who we are from the socket, so there is no sender_id.
#[derive(Serialize)]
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
    // TODO(you): later: MarkRead { conversation_id, up_to_seq }, Delivered { chat_id }
}

/// Server -> app.
#[derive(Deserialize)]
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
    /// Someone sent us a chat.
    ChatReceived { chat: Chat },
    /// The server stored the chat we sent (was `ChatSuccess`).
    ChatAck { chat_id: Uuid, chat: Chat },
    /// The server could not store the chat we sent (was `ChatError`).
    ChatFailed { chat_id: Uuid },
    Typing { sender_id: Uuid },
}
