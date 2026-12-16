use axum::extract::{ State, Json};

use crate::{
    appstate::AppState, 
    db::{
        rows::Chat,
        chats
    }, 
    errors::AppResult, 
    extractor::AuthUser, 
    models::request::SyncRequest
};

pub async fn sync_chat(
    State(state): State<AppState>,
    user: AuthUser,
    Json(seq): Json<SyncRequest>
) -> AppResult<Json<Vec<Chat>>>{
    let conversation_ids=chats::get_user_conversation_ids(&state.db, user.id).await?;
    let chats=chats::get_chats_after_seq_for_conversations(&state.db, &conversation_ids, seq.sync_seq).await?;
    Ok(
        Json(
            chats
        )
    )
}