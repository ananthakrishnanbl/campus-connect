use axum::{
    extract::{
        State,
        Json
    }
};
use uuid::Uuid;
use crate::{
    appstate::AppState, auth::{ password, tokens }, db::{
        user_tokens::{add_token_info, cycle_token}, users::{
            add_user,
            get_user_by_email,
            get_user_by_id,
            get_user_by_username,
        }
    }, errors::{ AppError, AppResult }, extractor::AuthUser, models::{
        request::{
            LoginType, LoginUser, RefreshRequest, RegisterUser
        }, response::User
    },
};

pub async fn register(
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
    .await
    .inspect_err(|e| eprintln!("add_user: {e:?}"))?;
    let tokens=tokens::issue_tokens(
        user_row.id, 
        state.jwt.access_ttl, 
        &state.jwt.encoding_key
    )
    .inspect_err(|e| eprintln!("add_user: {e:?}"))?;
    let hashed=tokens::hash_token(&tokens.refresh_tokens);
    let _=add_token_info(
        &state.db, 
        &hashed, 
        state.jwt.refresh_ttl, 
        user_row.id
    ).await
    .inspect_err(|e| eprintln!("add_user: {e:?}"))?;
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
        password::verify_password(&hashed, &input)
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
        let hashed=tokens::hash_token(&tokens.refresh_tokens);
        let _=add_token_info(
            &state.db, 
            &hashed, 
            state.jwt.refresh_ttl, 
            user_row.id
        ).await?;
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

pub async fn me(State(state): State<AppState>,user: AuthUser) -> AppResult<Json<User>>{
    let user_row=get_user_by_id(&state.db, user.id).await?
        .ok_or(AppError::InvalidToken)?;
    let tokens=tokens::issue_tokens(
        user_row.id, 
        state.jwt.access_ttl, 
        &state.jwt.encoding_key
    )?;
    let hashed=tokens::hash_token(&tokens.refresh_tokens);
    let _=add_token_info(
        &state.db, 
        &hashed, 
        state.jwt.refresh_ttl, 
        user_row.id
    ).await?;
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

pub async fn refresh(
    State(state): State<AppState>, 
    Json(req): Json<RefreshRequest>
)->AppResult<Json<User>>{
    let user_id=tokens::verify_refresh_token(&state.db,&req.refresh_token,req.user_id)
    .await?;
    let user_row=get_user_by_id(&state.db, user_id).await?
        .ok_or(AppError::InvalidToken)?;
    let tokens=tokens::issue_tokens(
        user_row.id, 
        state.jwt.access_ttl, 
        &state.jwt.encoding_key
    )?;
    let hashed=tokens::hash_token(&tokens.refresh_tokens);
    let old_token=tokens::hash_token(&req.refresh_token);
    let _=cycle_token(&state.db, &old_token, &hashed, state.jwt.refresh_ttl);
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