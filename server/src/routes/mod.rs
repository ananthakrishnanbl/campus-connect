use axum::{
    Router,
    routing::{ get, post},
};
use crate::appstate::AppState;
use crate::handler::{
    auth,
    profile
};

pub fn router(state: AppState) -> Router{
    Router::new()
    .route("/register",post(auth::register))
    .route("/login",post(auth::login))
    .route("/profile",get(profile::profile_of_user))
    .with_state(state)
}