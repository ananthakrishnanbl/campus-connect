use axum::extract::{Query, State, Json};
use serde::Deserialize;
use crate::{appstate::AppState, db::{rows::UserSearchRow, users}, errors::AppResult, extractor::AuthUser};


#[derive(Deserialize)]
pub struct SearchParams{
    pattern: String,
    from: i64,
}

pub async fn search(
    State(state): State<AppState>,
    user: AuthUser,
    Query(param): Query<SearchParams>
) -> AppResult<Json<Vec<UserSearchRow>>>{
    Ok(Json(
    users::search(&state.db, &param.pattern, user.id, param.from, param.from+10).await?
    ))
}