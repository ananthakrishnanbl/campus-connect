use axum::{
    Router,
    routing::{ get, post},
};
use crate::appstate::AppState;
use crate::handler::{
    auth,
    profile,
    websocket
};

pub fn router(state: AppState) -> Router{
    Router::new()
    .route("/me",get(auth::me))
    .route("/ws", get(websocket::ws_upgrade))
    .route("/register",post(auth::register))
    .route("/login",post(auth::login))
    .route("/refresh", post(auth::refresh))
    .route("/profile/me",get(profile::me))
    .route("/profile/{username}",get(profile::profile))
    .with_state(state)
}