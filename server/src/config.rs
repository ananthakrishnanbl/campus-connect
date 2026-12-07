use crate::errors::{AppResult,AppError};

#[derive(Clone)]
pub struct Config{
    pub jwt_secret: String,
    pub database_url: String,
    pub access_token_lifetime: u64,
    pub refresh_token_lifetime: u64,
}

impl Config{
    pub fn new()->AppResult<Self>{
        let database_url=std::env::var("DATABASE_URL")
            .map_err(|_| AppError::Config("DATABASE URL NOT FOUND".into()))?;
        let jwt_secret=std::env::var("JWT_SECRET")
            .map_err(|_| AppError::Config("JWT SECRET NOT FOUND".into()))?;
        let access_token_lifetime: u64=3*60*60;
        let refresh_token_lifetime: u64=30*24*60*60;
        Ok(
            Self { jwt_secret, database_url, access_token_lifetime, refresh_token_lifetime }
        )
    }
}