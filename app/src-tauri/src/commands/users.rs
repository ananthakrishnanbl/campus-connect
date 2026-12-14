use tauri::State;

use crate::{api::users::{self, UserSearchResult}, appstate::AppState, errors::{AppError, AppResult}};

#[tauri::command]
pub async fn search_user(
    state: State<'_,AppState>,
    from: i64,
    pattern: String
) -> AppResult<Vec<UserSearchResult>>{
    let token=state.session.read().await.as_ref()
        .ok_or(AppError::new(crate::errors::ErrorCode::InvalidToken, "THERE IS NO TOKEN"))?
        .user
        .tokens
        .access_tokens
        .clone();
    Ok(
    users::search_user(&state.config.http_url, &state.http, from, &token, &pattern).await?
    )
}