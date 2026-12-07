mod errors;
mod config;
mod appstate;
mod models;
mod db;
mod auth;
mod handler;

use errors::AppResult;
use config::Config;

#[tokio::main]
async fn main()->AppResult<()>{
    dotenvy::dotenv().ok();

    let config=Config::new();

    Ok(())
}