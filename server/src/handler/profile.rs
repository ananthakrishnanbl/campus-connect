use axum::extract::{
    State,
    Json
};

use crate::{
    appstate::AppState,
    db::users::get_user_by_id, 
    errors::{AppError,AppResult}, 
    extractor::AuthUser, 
    models::response::UserProfile
};

pub async fn profile_of_user(
    State(state): State<AppState>,
    auth: AuthUser
)->AppResult<Json<UserProfile>>{
    let user_row=get_user_by_id(&state.db, auth.id).await?
        .ok_or(AppError::InvalidToken)?;
    Ok( Json(
        UserProfile { 
            username: user_row.username, 
            name: user_row.name, 
            profile_pic: user_row.profile_pic, 
            bio: user_row.bio, 
            gender: user_row.gender 
        }
    ))
}