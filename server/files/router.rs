use axum::{
    Router
};

use crate::structs::AppState;

use sqlx::postgres::PgPool;

pub fn new_router(pool: PgPool)->Router{
    let state=AppState{
        pool,
    };
    Router::new()
    .with_state(state)
}