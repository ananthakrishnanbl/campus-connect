use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::{
    appstate::AppState,
    db::{self, models::Conversation},
    errors::AppResult,
    session,
};

/// Someone sent us a friend request. Nothing is stored locally; the UI shows it.
pub async fn on_request(
    app: &AppHandle,
    sender_id: Uuid,
    username: String,
    name: String,
    profile_pic: Option<String>,
) -> AppResult<()> {
    app.emit(
        "friend-request",
        json!({ "sender_id": sender_id, "username": username, "name": name, "profile_pic": profile_pic }),
    )?;
    Ok(())
}

/// Our request was accepted: a conversation now exists on the server, mirror it locally.
pub async fn on_accepted(
    app: &AppHandle,
    conversation_id: Uuid,
    friend_id: Uuid,
    username: String,
    name: String,
    profile_pic: Option<String>,
    friends_count: i64,
) -> AppResult<()> {
    let state = app.state::<AppState>();
    let user_id = session::user_id(&state).await?;

    let conversation = Conversation {
        conversation_id,
        user_id,
        peer_id: friend_id,
        last_seq: 0,
        unread_count: 0,
        last_message_at: None,
        chats_in_cache: 0,
    };
    db::conversations::insert_conversation(&state.db, &conversation).await?;

    app.emit(
        "friend-request-accepted",
        json!({
            "conversation_id": conversation_id,
            "friend_id": friend_id,
            "username": username,
            "name": name,
            "profile_pic": profile_pic,
            "friends_count": friends_count,
        }),
    )?;
    Ok(())
}
