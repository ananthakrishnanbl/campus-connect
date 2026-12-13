//! Builds and sends every request, and checks every response status.

use reqwest::{Method, RequestBuilder, Response, StatusCode, Url};
use serde::de::DeserializeOwned;

use crate::{
    appstate::AppState,
    error::{AppError, AppResult},
};

/// Each path segment is percent-encoded, so user input can't change the route.
pub(super) fn request(state: &AppState, method: Method, path: &[&str]) -> AppResult<RequestBuilder> {
    let mut url = Url::parse(&state.config.http_url)?;
    url.path_segments_mut()
        .map_err(|_| AppError::config("server URL cannot have a path"))?
        .pop_if_empty()
        .extend(path);
    Ok(state.http.request(method, url))
}

/// For endpoints that don't use the session, such as login and register.
pub(super) async fn send_public(request: RequestBuilder) -> AppResult<Response> {
    let response = request.send().await?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let body = response.bytes().await.unwrap_or_default();
    Err(AppError::from_server(status.as_u16(), &body))
}

/// Attaches the session's access token. A 401 ends the session.
pub(super) async fn send(state: &AppState, request: RequestBuilder) -> AppResult<Response> {
    let token = state
        .session
        .read()
        .await
        .as_ref()
        .map(|s| s.user.tokens.access_tokens.clone())
        .ok_or_else(AppError::not_logged_in)?;

    let result = send_public(request.bearer_auth(&token)).await;

    if let Err(error) = &result {
        if error.status == Some(StatusCode::UNAUTHORIZED.as_u16()) {
            expire_session(state, &token).await;
        }
    }
    result
}

/// Does nothing if the session has already ended or has a newer token, so a
/// late response can't log out a fresh login, and the signal fires only once.
async fn expire_session(state: &AppState, used_token: &str) {
    let mut session = state.session.write().await;
    if session
        .as_ref()
        .is_some_and(|s| s.user.tokens.access_tokens == used_token)
    {
        *session = None;
        state.session_expired.notify_one();
    }
}

pub(super) async fn json<T: DeserializeOwned>(response: Response) -> AppResult<T> {
    Ok(response.json().await?)
}
