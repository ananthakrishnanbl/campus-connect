use uuid::Uuid;

use super::events::ServerEvent;
use crate::{appstate::AppState, db::chats};

const MAX_BODY_CHARS: usize = 4000;

pub async fn chat(
    state: &AppState,
    chat_id: Uuid,
    sender_id: Uuid,
    receiver_id: Uuid,
    body: String,
) {
    let body = body.trim();
    if body.is_empty() || body.chars().count() > MAX_BODY_CHARS {
        super::push(state, sender_id, ServerEvent::ChatFailed { chat_id }).await;
        return;
    }

    let conversation_id = match chats::get_conversation_id(&state.db, sender_id, receiver_id).await {
        Ok(Some(id)) => id,
        _ => {
            super::push(state, sender_id, ServerEvent::ChatFailed { chat_id }).await;
            return;
        }
    };

    let chat = match chats::insert_chat(&state.db, chat_id, conversation_id, sender_id, body).await {
        Ok(chat) => chat,
        Err(_) => {
            super::push(state, sender_id, ServerEvent::ChatFailed { chat_id }).await;
            return;
        }
    };

    super::push(state, sender_id, ServerEvent::ChatAck { chat_id, chat: chat.clone() }).await;
    super::push(state, receiver_id, ServerEvent::ChatReceived { chat }).await;
}