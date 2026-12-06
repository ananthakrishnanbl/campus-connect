use jsonwebtoken::{
    decode, encode, get_current_timestamp, Algorithm, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPool;
use uuid::Uuid;
use sha2::{Digest, Sha256};
use crate::{
    db::{
        rows::UserTokenRow,
        user_tokens::get_token_info
    }, errors::{AppError, AppResult}, models::response::Tokens
};

#[derive(Serialize,Deserialize)]
struct Claims{
    uid: Uuid,
    exp: u64
}

fn get_access_token(
    id:Uuid,
    exp: u64,
    secret: &[u8]
) -> AppResult<String>{
    let claim= Claims{
        uid: id,
        exp: get_current_timestamp() + exp
    };
    let key=EncodingKey::from_secret(secret)?;
    Ok(
    encode(&Header::default(), &claim, &key)?
    )
}

pub fn verify_access_token(
    token: &str,
    secret: &[u8],
) -> AppResult<Uuid>{
    let key=DecodingKey::from_secret(secret)?;
    let user_id=decode::<Claims>(token, &key,&Validation::new(Algorithm::HS256))?.claims.uid;
    Ok(user_id)
}

fn get_refresh_token() -> AppResult<String>{
    let mut bytes=[0u8;32];
    let _= getrandom::fill(&mut bytes)?;
    let refresh_token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    Ok(refresh_token)
}

pub fn issue_tokens(
    id:Uuid,
    exp: u64,
    secret: &[u8]
) -> AppResult<Tokens>{
    Ok(
    Tokens{
        access_tokens: get_access_token(id, exp, secret)?,
        refresh_tokens: get_refresh_token()?
    }
    )
}

pub fn hash_token(
    token:&str
) ->String{
    let digest=Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub async fn verify_refresh_token(
    pool: &PgPool,
    token:&str,
    user_id: Uuid
) -> AppResult<Uuid>{
    let token_info=get_token_info(pool, token).await?
        .ok_or(AppError::InvalidToken)?;
    if token_info.user_id==user_id{
        Ok(user_id)
    }
    else{
        Err(AppError::InvalidToken)
    }
}