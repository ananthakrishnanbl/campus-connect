use std::{sync::Arc, time::Duration};
use axum::extract::ws::Message;
use dashmap::DashMap;
use jsonwebtoken::{DecodingKey, EncodingKey};
use sqlx::PgPool;
use tokio::sync::{Semaphore,mpsc};
use uuid::Uuid;
use crate::errors::AppResult;

pub struct JwtConfig {
    pub encoding_key: EncodingKey,
    pub decoding_key: DecodingKey,
    pub access_ttl: Duration,
    pub refresh_ttl: Duration,
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,                    // already cheap to clone (internally Arc)
    pub hash_limiter: Arc<Semaphore>,  // shared across all clones
    pub clients: Arc<DashMap<Uuid,mpsc::Sender<Message>>>,
    pub jwt: Arc<JwtConfig>,           // one allocation, cheap clones
}

impl JwtConfig {
    fn new(secret: &str, access_ttl: Duration, refresh_ttl: Duration) -> AppResult<Self> {
        Ok(
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes())?,
            decoding_key: DecodingKey::from_secret(secret.as_bytes())?,
            access_ttl,
            refresh_ttl,
        }
        )
    }
}

impl AppState{
    pub fn new(
        pool: PgPool,
        limit: usize,
        jwt_secret: String,
        access_ttl: u64,
        refresh_ttl: u64,
    ) -> AppResult<Self>{
        Ok(
            Self { 
                db: pool, 
                hash_limiter: Arc::new(Semaphore::const_new(limit)), 
                clients: Arc::new(DashMap::new()),
                jwt: Arc::new(
                    JwtConfig::new(
                        &jwt_secret, 
                        Duration::from_secs(access_ttl), 
                        Duration::from_secs(refresh_ttl),
                    )?
                )
            }
        )
    }
}