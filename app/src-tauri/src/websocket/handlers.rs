//! Decode one text frame and hand it to `services`. No SQL and no HTTP in here.
use tauri::{AppHandle, Emitter};

use super::event::ServerEvent;
use crate::services;

pub async fn handle_text(app: &AppHandle, text: &str) {
    let event = match serde_json::from_str::<ServerEvent>(text) {
        Ok(event) => event,
        Err(error) => {
            // Unknown or newer event type: ignore, but leave a trace.
            tracing::debug!(%error, "ignoring unreadable websocket frame");
            return;
        }
    };

    let result = match event {
        ServerEvent::ChatReceived { chat } => services::chats::on_received(app, chat).await,
        ServerEvent::ChatAck { chat_id, chat } => services::chats::on_ack(app, chat_id, chat).await,
        ServerEvent::ChatFailed { chat_id } => services::chats::on_failed(app, chat_id).await,
        ServerEvent::FriendRequest { sender_id, username, name, profile_pic } => {
            services::friends::on_request(app, sender_id, username, name, profile_pic).await
        }
        ServerEvent::FriendRequestAccepted {
            conversation_id,
            friend_id,
            username,
            name,
            profile_pic,
            friends_count,
        } => {
            services::friends::on_accepted(
                app,
                conversation_id,
                friend_id,
                username,
                name,
                profile_pic,
                friends_count,
            )
            .await
        }
        ServerEvent::Typing { sender_id } => {
            // Nothing to store: just tell the UI.
            app.emit("typing", sender_id).map_err(Into::into)
        }
    };

    if let Err(error) = result {
        tracing::warn!(%error, "websocket event handler failed");
    }
}
