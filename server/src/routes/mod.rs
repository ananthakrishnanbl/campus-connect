use axum::{
    Router,
    routing::{ get, post},
};
use crate::{appstate::AppState, handler::chats};
use crate::handler::{
    auth,
    profile,
    websocket,
    users,
    friends
};

pub fn router(state: AppState) -> Router{
    Router::new()
    .route("/me",get(auth::me))
    .route("/ws", get(websocket::ws_upgrade))
    .route("/register",post(auth::register))
    .route("/login",post(auth::login))
    .route("/refresh", post(auth::refresh))
    .route("/search",get(users::search))
    .route("/friendrequests", get(friends::friend_requests))
    .route("/friendrequests/{id}/send", post(friends::send_friend_request))
    .route("/friendrequests/{id}/accept", post(friends::accept_friend_request))
    .route("/friendrequests/{id}/decline", post(friends::decline_friend_request))
    .route("/profile/me",get(profile::me))
    .route("/profile/{userid}",get(profile::profile))
    .route("/sync/chat", post(chats::sync_chat))
    .route("/friends/{from}/{to}",get(friends::friends))
    .with_state(state)
}