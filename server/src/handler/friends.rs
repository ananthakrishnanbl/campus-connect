use axum::{Json, extract::{Path, Query, State}};
use serde::Deserialize;
use uuid::Uuid;
use crate::{
    appstate::AppState, db::{
        chats, friends, rows::{FriendInfo, PendingRequestRow}
    }, errors::AppResult, extractor::AuthUser, models::response::{
        RequestAccept, RequestDeclined, RequestSent
    }, websocket,
};

#[derive(Deserialize)]
pub struct FriendRequestParams{
    from: i64,
    to: i64,
}

pub async fn friends(
    State(state): State<AppState>,
    user: AuthUser,
    Path((from,to)): Path<(i64,i64)>
)-> AppResult<Json<Vec<FriendInfo>>>{
    Ok(
        Json(
            friends::friends(
                &state.db, 
                user.id, 
                from, 
                to
            ).await?
        )
    )
}

pub async fn friend_requests(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<FriendRequestParams>
) -> AppResult<Json<Vec<PendingRequestRow>>>{
    Ok(
        Json(
            friends::pending_requests(&state.db, user.id, params.from, params.to).await?
        )
    )
}

pub async fn send_friend_request(
    State(state): State<AppState>,
    user: AuthUser,
    Path(friend_id): Path<Uuid>
) -> AppResult<Json<RequestSent>>{
    let request=friends::send_request(&state.db, 
        user.id, 
        friend_id).await?;
    
    let sent=RequestSent{
        sender_id: request.sender_id,
        receiver_id: request.reciever_id,
        status: request.status.clone()
    };
    let event=websocket::events::WebSocketEvent::FriendRequest { 
        sender_id: request.sender_id, 
        username: request.sender_username, 
        name: request.sender_name, 
        profile_pic: request.sender_profile_pic 
    };
    websocket::push(&state, request.reciever_id, event).await;
    Ok(Json(sent))
}

pub async fn accept_friend_request(
    State(state): State<AppState>,
    user: AuthUser,
    Path(sender_id): Path<Uuid>,
) -> AppResult<Json<RequestAccept>> {
    let f = friends::accept_request(&state.db, user.id, sender_id).await?;
    let conversation=chats::create_conversation(
        &state.db, 
        f.acceptor_id, 
        f.sender_id).await?;
    let event=websocket::events::WebSocketEvent::AcceptedFriendRequest { 
        conversation_id: conversation.conversation_id,
        friend_id: f.acceptor_id, 
        username: f.acceptor_username.clone(), 
        name: f.acceptor_name.clone(), 
        profile_pic: f.acceptor_profile_pic.clone(), 
        friends_count: friends::friend_count(&state.db, f.sender_id).await?
    };
    websocket::push(&state, f.sender_id, event).await;
    Ok(Json(RequestAccept {
        conversation_id: conversation.conversation_id,
        friend_id: f.sender_id,
        status: f.status,
        name: f.sender_name,
        username: f.sender_username,
        profile_pic: f.sender_profile_pic,
    }))
}

pub async fn decline_friend_request(
    State(state): State<AppState>,
    user: AuthUser,
    Path(sender_id): Path<Uuid>,
) -> AppResult<Json<RequestDeclined>> {
    let (sender_id, status) = friends::decline_request(&state.db, user.id, sender_id).await?;
    Ok(Json(RequestDeclined { sender_id, status }))
}