use axum::{
    Router,
    routing::{ get, post},
};
use crate::appstate::AppState;
use crate::handler::{
    auth
};

pub fn router(state: AppState) -> Router{
    Router::new()
    .route("/register",post(auth::register))
    .route("/login",post(auth::login))
    .with_state(state)
}