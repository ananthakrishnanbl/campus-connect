use tauri::State;

use crate::{api::friends::{self, PendingRequest}, appstate::AppState, errors::{AppError, AppResult}};

#[tauri::command]
pub async fn recieved_friend_requests(
    state: State<'_,AppState>,
    from: i64,
    to: i64,
) -> AppResult<Vec<PendingRequest>>{
    let token=state.session.read().await.as_ref()
        .ok_or(AppError::new(crate::errors::ErrorCode::InvalidToken, "THERE IS NO TOKEN"))?
        .user
        .tokens
        .access_tokens
        .clone();
    Ok(
        friends::pending_request(&state.config.http_url, &state.http, from, to, &token).await?
    )
}