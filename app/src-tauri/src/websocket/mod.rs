//! Transport only: connect, reconnect, ping, send, receive.
//! What an event *means* lives in `handlers` and `services`.
pub mod event;
pub mod handlers;

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::mpsc;
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Message},
};

use crate::{
    appstate::AppState,
    errors::{AppError, AppResult, ErrorCode},
    services, session,
};
use event::ClientEvent;

const MAX_BACKOFF: Duration = Duration::from_secs(30);

/// Keeps the socket alive for as long as someone is logged in.
/// Spawned by `session::begin`, aborted by `session::end`.
pub async fn run(app: AppHandle) {
    let mut backoff = Duration::from_secs(1);
    loop {
        let state = app.state::<AppState>();
        // No session (logged out): stop the loop.
        let Ok(token) = session::access_token(&state).await else { return };
        let url = state.api.ws_url();

        match connect_once(&app, &url, &token).await {
            Ok(()) => backoff = Duration::from_secs(1), // was connected, then dropped
            Err(error) => {
                tracing::warn!(%error, "websocket connection failed");
                if error.requires_login() {
                    // The access token probably expired: get new tokens and try again.
                    match session::renew_tokens(&app).await {
                        Ok(()) => backoff = Duration::from_secs(1),
                        Err(e) if e.requires_login() => {
                            // The refresh token is dead too: send the user to the login screen.
                            state.session_expired.notify_one();
                            return;
                        }
                        Err(_) => backoff = (backoff * 2).min(MAX_BACKOFF), // offline
                    }
                } else {
                    backoff = (backoff * 2).min(MAX_BACKOFF);
                }
            }
        }
        tokio::time::sleep(backoff).await;
    }
}

/// One connection. Returns when it drops.
async fn connect_once(app: &AppHandle, url: &str, token: &str) -> AppResult<()> {
    let mut req = url.into_client_request()?;
    req.headers_mut().insert(
        "Authorization",
        format!("Bearer {token}")
            .parse()
            .map_err(|_| AppError::new(ErrorCode::Forbidden, "invalid token"))?,
    );
    let (ws, _) = connect_async(req).await?;
    let (mut sink, mut stream) = ws.split();
    let (tx, mut rx) = mpsc::channel::<Message>(64);

    let state = app.state::<AppState>();
    match state.session.write().await.as_mut() {
        Some(session) => session.ws_tx = Some(tx.clone()),
        None => return Err(AppError::new(ErrorCode::Forbidden, "not logged in")),
    }

    let _ = app.emit("ws-connected", ());

    // Catch up after every (re)connect: flush pending chats, then HTTP sync.
    let sync_app = app.clone();
    tauri::async_runtime::spawn(async move {
        services::chats::on_connected(&sync_app).await;
    });

    let mut send_task = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(25));
        loop {
            tokio::select! {
                maybe = rx.recv() => match maybe {
                    Some(msg) => {
                        if sink.send(msg).await.is_err() { break; }
                    }
                    None => break,
                },
                _ = ticker.tick() => {
                    if sink.send(Message::Ping(Vec::new().into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    let app_for_recv = app.clone();
    let mut recv_task = tokio::spawn(async move {
        loop {
            // any incoming frame (including pongs) resets this 60s idle timer
            match tokio::time::timeout(Duration::from_secs(60), stream.next()).await {
                Err(_) => break,
                Ok(None) => break,
                Ok(Some(Err(_))) => break,
                Ok(Some(Ok(Message::Close(_)))) => break,
                Ok(Some(Ok(Message::Text(text)))) => {
                    handlers::handle_text(&app_for_recv, text.as_str()).await;
                }
                Ok(Some(Ok(_))) => {}
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    if let Some(session) = state.session.write().await.as_mut() {
        if session.ws_tx.as_ref().is_some_and(|t| t.same_channel(&tx)) {
            session.ws_tx = None;
        }
    }

    let _ = app.emit("ws-disconnected", ());
    Ok(())
}

/// Send one event to the server. Fails with `ConnectionClosed` when the socket is down.
pub async fn send(app: &AppHandle, event: &ClientEvent) -> AppResult<()> {
    let json = serde_json::to_string(event)?;
    let state = app.state::<AppState>();
    let tx = state
        .session
        .read()
        .await
        .as_ref()
        .and_then(|s| s.ws_tx.clone())
        .ok_or_else(|| AppError::new(ErrorCode::ConnectionClosed, "chat connection closed"))?;
    tx.send(Message::Text(json.into())).await?;
    Ok(())
}
