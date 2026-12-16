use uuid::Uuid;

use super::events::WebSocketEvent;
use crate::{
    appstate::AppState, db::{
        chats,
    }
};

pub async fn chat(
    state: &AppState,
    chat_id: Uuid,
    sender_id: Uuid,
    reciever_id: Uuid,
    message: String
){
    let conversation_id= match chats::get_conversation_id(
        &state.db, 
        sender_id, 
        reciever_id
    ).await {
        Ok(Some(id))=> id,
        _ => {
            let event=WebSocketEvent::ChatError { chat_id };
            super::push(state,sender_id,event).await;
            return;
        },
    };
    let chat = match chats::insert_chat(
        &state.db, 
        chat_id, 
        conversation_id, 
        sender_id, 
        &message
    ).await {
        Ok(chat)=> chat,
        Err(_)=> {
            let event=WebSocketEvent::ChatError { chat_id };
            super::push(state,sender_id,event).await;
            return;
        },
    };
    let event=WebSocketEvent::ChatSuccess { chat_id, chat: chat.clone() };
    super::push(state,sender_id,event).await;
    let event=WebSocketEvent::ChatRecieved { chat };
    super::push(state,reciever_id,event).await;
}