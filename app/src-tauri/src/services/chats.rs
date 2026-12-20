use chrono::Utc;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::{
    api,
    appstate::AppState,
    db::{
        self,
        models::{Chat, Conversation},
    },
    errors::{AppError, AppResult, ErrorCode},
    session,
    websocket::{self, event::ClientEvent},
};

/// How many chats of one conversation the app keeps, and how many it fetches on catch-up.
/// Keep it equal to (or below) the backend's limit for GET /conversations/{id}/chats.
const CACHE_LIMIT: i64 = 200;

// ---------- after every (re)connect ----------

/// Order matters: resend what we couldn't send, then fetch what we missed.
pub async fn on_connected(app: &AppHandle) {
    if let Err(error) = flush_pending(app).await {
        tracing::warn!(%error, "could not flush pending chats");
    }
    if let Err(error) = sync(app).await {
        tracing::warn!(%error, "sync failed");
    }
}

/// Resend chats that are still `pending`. Safe to repeat: the id is client-generated
/// and the server ignores duplicates.
pub async fn flush_pending(app: &AppHandle) -> AppResult<()> {
    let state = app.state::<AppState>();
    let user_id = session::user_id(&state).await?;

    for chat in db::chats::get_pending_chats(&state.db).await? {
        // Pending chats of another account on this device are not ours to send.
        if chat.sender_id != user_id {
            continue;
        }
        let Some(receiver_id) =
            db::conversations::get_peer_id(&state.db, user_id, chat.conversation_id).await?
        else {
            // The conversation is gone locally: this chat can never be delivered.
            db::chats::update_status(&state.db, chat.id, "failed").await?;
            continue;
        };
        let event = ClientEvent::SendChat {
            chat_id: chat.id,
            receiver_id,
            body: chat.body,
        };
        websocket::send(app, &event).await?;
    }
    Ok(())
}

/// GET /sync with 0 (a summary of every conversation), then compare with what we have.
pub async fn sync(app: &AppHandle) -> AppResult<()> {
    let state = app.state::<AppState>();
    let user_id = session::user_id(&state).await?;
    let token = session::access_token(&state).await?;

    let info = api::chats::sync(&state.api, &token, 0).await?;

    for c in info.chat {
        let local_last_seq =
            db::conversations::get_last_seq(&state.db, user_id, c.conversation_id).await?;

        // Conversation row: create it if we never saw it, otherwise refresh the summary.
        if local_last_seq.is_none() {
            let conversation = Conversation {
                conversation_id: c.conversation_id,
                user_id,
                peer_id: c.peer_id,
                last_seq: 0,
                unread_count: c.unread_count,
                last_message_at: Some(c.last_messaged_at),
                chats_in_cache: 0,
            };
            db::conversations::insert_conversation(&state.db, &conversation).await?;
        } else {
            db::conversations::update_unread_count(&state.db, user_id, c.conversation_id, c.unread_count).await?;
            db::conversations::update_last_message_at(&state.db, user_id, c.conversation_id, Some(c.last_messaged_at)).await?;
        }

        // Messages: fetch only when the server is ahead of us.
        let have = local_last_seq.unwrap_or(0);
        if c.last_seq > have {
            let missed = api::chats::fetch_chats_after(
                &state.api,
                &token,
                c.conversation_id,
                have,
                CACHE_LIMIT,
            )
            .await?;
            db::chats::insert_chats(&state.db, &missed).await?;
            db::conversations::update_last_seq(&state.db, user_id, c.conversation_id, c.last_seq).await?;
            trim(&state, user_id, c.conversation_id).await?;
        }
    }

    app.emit("chats-synced", ())?;
    Ok(())
}

// ---------- user action ----------

/// Called by the `send_chat` command. Saves locally first, so the UI is instant and
/// nothing is lost when offline.
pub async fn send(app: &AppHandle, receiver_id: Uuid, body: String) -> AppResult<Chat> {
    let state = app.state::<AppState>();
    let user_id = session::user_id(&state).await?;

    let conversation_id = db::conversations::get_conversation_id(&state.db, user_id, receiver_id)
        .await?
        .ok_or_else(|| AppError::new(ErrorCode::NotFriends, "you are not friends with this user"))?;

    let chat = Chat {
        id: Uuid::new_v4(),
        conversation_id,
        seq: None,
        body,
        sender_id: user_id,
        status: "pending".into(),
        created_at: Some(Utc::now()),
        delivered_at: None,
        read_at: None,
    };
    db::chats::insert_chat(&state.db, &chat).await?;

    // If the socket is down this fails, the chat stays `pending`, and `flush_pending` sends it later.
    let event = ClientEvent::SendChat {
        chat_id: chat.id,
        receiver_id,
        body: chat.body.clone(),
    };
    if let Err(error) = websocket::send(app, &event).await {
        tracing::debug!(%error, "chat left pending, socket not available");
    }
    Ok(chat)
}

// ---------- server events ----------

/// Someone sent us a chat.
pub async fn on_received(app: &AppHandle, chat: Chat) -> AppResult<()> {
    let state = app.state::<AppState>();
    let user_id = session::user_id(&state).await?;

    let inserted = db::chats::insert_chat(&state.db, &chat).await?;
    if !inserted {
        return Ok(()); // already had it (it also arrived through sync)
    }

    let touched = match chat.seq {
        Some(seq) => {
            db::conversations::touch(&state.db, user_id, chat.conversation_id, seq, chat.created_at).await?
        }
        None => true,
    };
    if !touched {
        // A conversation we don't know yet (e.g. accepted while we were offline).
        // Sync creates it and fixes the counters.
        tracing::debug!("chat for an unknown conversation, syncing");
        sync(app).await?;
    } else if chat.sender_id != user_id {
        db::conversations::add_unread(&state.db, user_id, chat.conversation_id, 1).await?;
        trim(&state, user_id, chat.conversation_id).await?;
    }

    app.emit("chat-received", &chat)?;
    Ok(())
}

/// The server stored a chat we sent: it now has a seq and a server time.
pub async fn on_ack(app: &AppHandle, chat_id: Uuid, chat: Chat) -> AppResult<()> {
    let state = app.state::<AppState>();
    let user_id = session::user_id(&state).await?;

    // Normally a no-op (the pending row exists); keeps us correct if it was trimmed or never saved.
    db::chats::insert_chat(&state.db, &chat).await?;
    db::chats::mark_sent(&state.db, chat_id, chat.seq, chat.created_at).await?;

    if let Some(seq) = chat.seq {
        db::conversations::touch(&state.db, user_id, chat.conversation_id, seq, chat.created_at).await?;
    }
    trim(&state, user_id, chat.conversation_id).await?;

    app.emit("chat-sent", &chat)?;
    Ok(())
}

pub async fn on_failed(app: &AppHandle, chat_id: Uuid) -> AppResult<()> {
    let state = app.state::<AppState>();
    db::chats::update_status(&state.db, chat_id, "failed").await?;
    app.emit("chat-failed", chat_id)?;
    Ok(())
}

// ---------- helpers ----------

/// Keep the newest CACHE_LIMIT chats of the conversation, then fix the counter.
async fn trim(state: &AppState, user_id: Uuid, conversation_id: Uuid) -> AppResult<()> {
    db::chats::delete_chats_beyond_limit(&state.db, conversation_id, CACHE_LIMIT).await?;
    db::conversations::refresh_chats_in_cache(&state.db, user_id, conversation_id).await?;
    Ok(())
}
