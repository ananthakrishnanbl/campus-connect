use tauri::State;
use uuid::Uuid;

use crate::{
    api::friends::{self, AcceptedFriend, DeclinedRequest, PendingRequest, RequestSent},
    appstate::AppState,
    errors::{AppError, AppResult, ErrorCode},
};


async fn access_token(state: &AppState) -> AppResult<String> {
    Ok(state
        .session
        .read()
        .await
        .as_ref()
        .ok_or(AppError::new(ErrorCode::InvalidToken, "THERE IS NO TOKEN"))?
        .user
        .tokens
        .access_tokens
        .clone())
} 
    
#[tauri::command]
pub async fn recieved_friend_requests(
    state: State<'_,AppState>,
    from: i64,
    to: i64,
) -> AppResult<Vec<PendingRequest>>{
    let token=access_token(&state).await?;
    Ok(
        friends::pending_request(&state.config.http_url, &state.http, from, to, &token).await?
    )
}

#[tauri::command]
pub async fn accept_friend_request(
    state: State<'_, AppState>,
    sender_id: Uuid,
) -> AppResult<AcceptedFriend> {
    let token = access_token(&state).await?;
    friends::accept_request(&state.config.http_url, &state.http, sender_id, &token).await
}

#[tauri::command]
pub async fn decline_friend_request(
    state: State<'_, AppState>,
    sender_id: Uuid,
) -> AppResult<DeclinedRequest> {
    let token = access_token(&state).await?;
    friends::decline_request(&state.config.http_url, &state.http, sender_id, &token).await
}

#[tauri::command]
pub async fn send_friend_request(
    state: State<'_, AppState>,
    friend_id: Uuid,
) -> AppResult<RequestSent> {
    let token = access_token(&state).await?;
    friends::send_request(&state.config.http_url, &state.http, friend_id, &token).await
}