use axum::extract::{
    State,
    Json,
    Path
};
use uuid::Uuid;

use crate::{
    appstate::AppState, 
    db::{friends, users::{get_user_by_id}}, 
    errors::{AppError,AppResult}, 
    extractor::AuthUser, 
    models::response::{
        UserProfile,
        SelfProfile
    }
};

pub async fn me(
    State(state): State<AppState>,
    auth: AuthUser
)->AppResult<Json<SelfProfile>>{
    let user_row=get_user_by_id(&state.db, auth.id).await?
        .ok_or(AppError::InvalidToken)?;
    let friend_count=friends::friend_count(&state.db, auth.id).await?;
    Ok( Json(
        SelfProfile { 
            username: user_row.username, 
            name: user_row.name, 
            profile_pic: user_row.profile_pic, 
            bio: user_row.bio, 
            gender: user_row.gender ,
            friend_count
        }
    ))
}

pub async fn profile(
    State(state): State<AppState>,
    _: AuthUser,
    Path(id): Path<Uuid>
) -> AppResult<Json<UserProfile>>{
    let user_row=get_user_by_id(&state.db, id).await?
        .ok_or(AppError::NotFound("ID IS NOT VALID"))?;
    let friend_count=friends::friend_count(&state.db, id).await?;
    Ok( Json(
        UserProfile { 
            username: user_row.username, 
            name: user_row.name, 
            profile_pic: user_row.profile_pic, 
            bio: user_row.bio, 
            gender: user_row.gender ,
            friend_count
        }
    ))
}