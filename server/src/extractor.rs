use axum::{
    extract::{FromRef,FromRequestParts},
    http::{
        header::AUTHORIZATION,
        request::Parts
    },
};
use serde::Serialize;
use uuid::Uuid;
use crate::{
    appstate::AppState, 
    errors::AppError,
    auth::tokens::verify_access_token
};

#[derive(Serialize)]
pub struct AuthUser{
    pub id: Uuid
}

impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection>
    {
        let state=AppState::from_ref(state);
        let headers=parts.headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(AppError::MissingToken)?;
        let token=headers.strip_prefix("Bearer ").ok_or(AppError::InvalidToken)?;
        let id=verify_access_token(token, &state.jwt.decoding_key)?;

        Ok(
            Self { id }
        )
    }
}