use axum::{Json, extract::{Query, State}};
use serde::Deserialize;
use crate::{appstate::AppState, db::{friends, rows::PendingRequestRow}, errors::AppResult, extractor::AuthUser};

#[derive(Deserialize)]
pub struct FriendRequestParams{
    from: i64,
    to: i64,
}

pub async fn friend_requests(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<FriendRequestParams>
) -> AppResult<Json<Vec<PendingRequestRow>>>{
    Ok(
        Json(
            friends::pending_requests(&state.db, user.id, params.from, params.to).await?
        )
    )
}