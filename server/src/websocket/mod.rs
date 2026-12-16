pub mod events;
pub mod chats;

use std::{ time::Duration};
use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use uuid::Uuid;
use tokio::sync::mpsc;

use crate::{appstate::AppState, websocket::events::WebSocketEvent::ChatSent};
use events::WebSocketEvent::{
    self,
};


pub async fn handle_ws(
    socket: WebSocket,
    user_id: Uuid,
    state: AppState,
)->(){
    let (mut sink, mut stream)=socket.split();
    let (tx, mut rx)=mpsc::channel::<Message>(64);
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

    let rec_state=state.clone();
    let mut recv_task = tokio::spawn(async move {
        loop {
            // any incoming frame (including pongs) resets this 60s idle timer
            match tokio::time::timeout(Duration::from_secs(60), stream.next()).await {
                Err(_) => break,                          // idle timeout
                Ok(None) => break,                        // stream ended
                Ok(Some(Err(_))) => break,                // protocol/network error
                Ok(Some(Ok(Message::Close(_)))) => break, // client closed
                Ok(Some(Ok(Message::Text(text)))) => {
                    handle_text(&rec_state, user_id, text.as_str()).await;
                }
                Ok(Some(Ok(_))) => {} // Ping/Pong/Binary: ignore
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    // cleanup, but only if the registry still holds OUR sender
    state.clients.remove_if(&user_id, |_, s| s.same_channel(&tx));

    ()
}

async fn handle_text(state: &AppState, id: Uuid, text: &str) {
    let event=match serde_json::from_str::<WebSocketEvent>(text){
        Ok(event)=> event,
        Err(_) => return,
    };
    match event {
        ChatSent { 
            chat_id,
            sender_id, 
            reciever_id, 
            message 
        } => chats::chat(state, chat_id, id, reciever_id, message).await,
        _=> (),
    };
}


pub async fn push(state: &AppState, to: Uuid, event: WebSocketEvent) {
    let Ok(json) = serde_json::to_string(&event) else { return };

    // Clone the sender; the temporary Ref (and its shard lock) is dropped at the end of this statement.
    let tx = state.clients.get(&to).map(|entry| entry.value().clone());

    if let Some(tx) = tx {
        // try_send never waits: if the user's queue is full, drop the push.
        let _ = tx.try_send(Message::Text(json.into()));
    }
}