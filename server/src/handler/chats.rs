use axum::extract::{Json, Query, State};

use crate::{
    appstate::AppState,
    db::chats,
    errors::AppResult,
    extractor::AuthUser,
    models::{request::SyncRequest, response::SyncInfo},
};


pub async fn sync(
    State(state): State<AppState>,
    user: AuthUser,
    Query(req): Query<SyncRequest>,
) -> AppResult<Json<SyncInfo>> {
    let chat = chats::get_sync_chat_info(&state.db, user.id, req.sync_seq).await?;
    Ok(Json(SyncInfo { chat }))
}