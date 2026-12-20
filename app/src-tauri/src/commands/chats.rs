use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::{
    appstate::AppState,
    db::{
        self,
        models::{Chat, Conversation},
    },
    errors::{AppError, AppResult, ErrorCode},
    services, session,
};

const MAX_BODY_CHARS: usize = 4000;

/// The UI shows the returned chat immediately (status "pending"), then listens for
/// "chat-sent" / "chat-failed" to update it.
#[tauri::command]
pub async fn send_chat(app: AppHandle, receiver_id: Uuid, body: String) -> AppResult<Chat> {
    let body = body.trim().to_string();
    if body.is_empty() {
        return Err(AppError::new(ErrorCode::ValidationFailed, "message is empty"));
    }
    if body.chars().count() > MAX_BODY_CHARS {
        return Err(AppError::new(ErrorCode::ValidationFailed, "message is too long"));
    }
    services::chats::send(&app, receiver_id, body).await
}

/// Chat list screen: most recent conversation first.
#[tauri::command]
pub async fn get_conversations(state: State<'_, AppState>) -> AppResult<Vec<Conversation>> {
    let user_id = session::user_id(&state).await?;
    db::conversations::get_conversations(&state.db, user_id).await
}

/// One conversation, offset 0 = newest. Returned oldest first, ready to display.
#[tauri::command]
pub async fn get_conversation_chats(
    state: State<'_, AppState>,
    conversation_id: Uuid,
    offset: i64,
    limit: i64,
) -> AppResult<Vec<Chat>> {
    db::chats::get_conversation_chats_page(&state.db, conversation_id, offset, limit).await
}
