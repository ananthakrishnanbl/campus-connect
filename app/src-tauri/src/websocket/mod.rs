use futures_util::{SinkExt, StreamExt};
use tauri::{AppHandle, Emitter, Manager};
use std::time::Duration;
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Message},
};
use tokio::sync::mpsc;
use crate::{appstate::AppState, errors::{AppError, AppResult, ErrorCode}};

pub async fn ws_connect(
    app: &AppHandle,
    url: &str,
    token: &str,
)-> AppResult<()>{
    let mut req=url.into_client_request()?;
    req.headers_mut().insert(
        "Authorization",
        format!("Bearer {token}")
            .parse()
            .map_err(|_| AppError::new(ErrorCode::Forbidden, "invalid token"))?,
    );
    let (ws,_)=connect_async(req).await?;
    let (mut sink,mut stream)=ws.split();
    let (tx, mut rx)=mpsc::channel::<Message>(64);

    let state = app.state::<AppState>();

    match state.session.write().await.as_mut() {
        Some(session) => session.ws_tx = Some(tx.clone()),
        None => return Err(AppError::new(ErrorCode::Forbidden, "not logged in")),
    }

    let _=app.emit("ws-connected",());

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
                Err(_) => break,                          // idle timeout
                Ok(None) => break,                        // stream ended
                Ok(Some(Err(_))) => break,                // protocol/network error
                Ok(Some(Ok(Message::Close(_)))) => break, // client closed
                Ok(Some(Ok(Message::Text(text)))) => {
                    handle_text(&app_for_recv,text.as_str()).await;
                }
                Ok(Some(Ok(_))) => {} // Ping/Pong/Binary: ignore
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

    let _=app.emit("ws-disconnected",());

    Ok(())
}

async fn handle_text(app: &AppHandle,message: &str){
    println!("Message {message}");
}