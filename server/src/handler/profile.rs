use axum::extract::{
    State,
    Json,
    Path
};

use crate::{
    appstate::AppState,
    db::users::{get_user_by_id,get_user_by_username}, 
    errors::{AppError,AppResult}, 
    extractor::AuthUser, 
    models::response::UserProfile
};

pub async fn me(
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

pub async fn profile(
    State(state): State<AppState>,
    _: AuthUser,
    Path(name): Path<String>
) -> AppResult<Json<UserProfile>>{
    let user_row=get_user_by_username(&state.db, &name).await?
        .ok_or(AppError::NotFound("ID IS NOT VALID"))?;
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