pub mod chats;
pub mod events;

use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::appstate::AppState;
use events::{ClientEvent, ServerEvent};

pub async fn handle_ws(socket: WebSocket, user_id: Uuid, state: AppState) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::channel::<Message>(64);
    state.clients.insert(user_id, tx.clone());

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

    let rec_state = state.clone();
    let mut recv_task = tokio::spawn(async move {
        loop {
            // any incoming frame (including pongs) resets this 60s idle timer
            match tokio::time::timeout(Duration::from_secs(60), stream.next()).await {
                Err(_) => break,
                Ok(None) => break,
                Ok(Some(Err(_))) => break,
                Ok(Some(Ok(Message::Close(_)))) => break,
                Ok(Some(Ok(Message::Text(text)))) => {
                    handle_text(&rec_state, user_id, text.as_str()).await;
                }
                Ok(Some(Ok(_))) => {}
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    // cleanup, but only if the registry still holds OUR sender
    state.clients.remove_if(&user_id, |_, s| s.same_channel(&tx));
}

async fn handle_text(state: &AppState, user_id: Uuid, text: &str) {
    let event = match serde_json::from_str::<ClientEvent>(text) {
        Ok(event) => event,
        Err(_) => return,
    };
    match event {
        ClientEvent::SendChat { chat_id, receiver_id, body } => {
            chats::chat(state, chat_id, user_id, receiver_id, body).await
        }
        ClientEvent::Typing { receiver_id } => {
            // TODO(you): only forward if the two are friends / share a conversation.
            push(state, receiver_id, ServerEvent::Typing { sender_id: user_id }).await
        }
    }
}

pub async fn push(state: &AppState, to: Uuid, event: ServerEvent) {
    let Ok(json) = serde_json::to_string(&event) else { return };

    // Clone the sender; the temporary Ref (and its shard lock) is dropped at the end of this statement.
    let tx = state.clients.get(&to).map(|entry| entry.value().clone());

    if let Some(tx) = tx {
        // try_send never waits: if the user's queue is full, drop the push.
        // That is exactly why the app also syncs over HTTP after every connect.
        let _ = tx.try_send(Message::Text(json.into()));
    }
}