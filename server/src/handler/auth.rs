use axum::extract::{
    State,
    Json
};
use crate::appstate::AppState;
use crate::auth::password::verify_password;
use crate::auth::{
    password,
    tokens
};
use crate::errors::{AppError,AppResult};
use crate::db::{
    users::{
        add_user,
        get_user_by_email,
        get_user_by_id,
        get_user_by_username,
    }
};
use crate::models::{
    request::{
        RegisterUser,
        LoginType,
        LoginUser
    },
    response::{
        User
    }
};

pub async fn create_account(
    State(state): State<AppState>,
    Json(user): Json<RegisterUser>
) -> AppResult<Json<User>>{
    user.validate()?;
    user.isunique(&state.db).await?;
    let permit=state.hash_limiter.acquire_owned().await
        .map_err(|e| AppError::Internal(format!("hash_limiter: {e}")))?;

    let input=user.password;
    let hash=tokio::task::spawn_blocking(move ||{
        let _permit=permit;
        password::hash_password(&input)
    }).await??;
    let user_row=add_user(
        &state.db,
        &user.username,
        &user.name,
        &user.email,
        &hash,
        user.bio, 
        user.profile_pic,
        user.gender
    )
    .await?;
    let tokens=tokens::issue_tokens(
        user_row.id, 
        state.jwt.access_ttl, 
        &state.jwt.encoding_key
    )?;
    Ok(
        Json(
        User { 
            id: user_row.id, 
            username: user_row.username, 
            profile_pic: user_row.profile_pic, 
            tokens 
        }
        )
    )

}

pub async fn login(
    State(state): State<AppState>,
    Json(user): Json<LoginUser>
) -> AppResult<Json<User>>{
    let login_type=user.validate()?;
    let user_row=match login_type {
        LoginType::UserName(username) => get_user_by_username(
            &state.db,
            &username
        ).await?,
        LoginType::Email(email)=> get_user_by_email(
            &state.db,
            &email
        ).await?,
    }
    .ok_or(AppError::InvalidCredentials)?;

    let permit=state.hash_limiter.acquire_owned().await
        .map_err(|e| AppError::Internal(format!("hash_limiter: {e}")))?;

    let hashed=user_row.password;
    let input=user.password;
    
    let verified=tokio::task::spawn_blocking( move ||{
        let _permit=permit;
        verify_password(&hashed, &input)
    }).await??;

    if !verified{
        Err(
            AppError::InvalidCredentials
        )
    }
    else{
        let tokens=tokens::issue_tokens(
            user_row.id, 
            state.jwt.access_ttl, 
            &state.jwt.encoding_key
        )?;
        Ok(
            Json(
                User { 
                    id: user_row.id, 
                    username: user_row.username, 
                    profile_pic: user_row.profile_pic, 
                    tokens
                }
            )
        )
    }

}