mod errors;
mod config;
mod appstate;
mod models;
mod db;
mod auth;
mod extractor;
mod websocket;
mod handler;
mod routes;

use errors::AppResult;
use config::Config;
use appstate::AppState;

#[tokio::main]
async fn main()->AppResult<()>{
    dotenvy::dotenv().ok();

    let config=Config::new()?;
    let pool=db::connect(&config.database_url).await?;
    let _=db::init(&pool).await?;
    let state=AppState::new(
        pool,
        3,
        config.jwt_secret, 
        config.access_token_lifetime,
        config.refresh_token_lifetime
    )?;
    let router=routes::router(state);

    let listener=tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await?;

    axum::serve(listener,router).await?;

    Ok(())
}