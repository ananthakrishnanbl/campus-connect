use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier, Error },
    Argon2,
};

use jsonwebtoken::{
    decode, encode, get_current_timestamp, Algorithm, DecodingKey, EncodingKey, Header, Validation,
};

use serde::{Serialize,Deserialize};

use crate::structs::tokens;


pub fn hash(password: &str)-> Result<String,Error>{
    Ok(Argon2::default().hash_password(password.as_bytes())?.to_string())
}

pub fn verify(password: &str, hash: &str)-> Result<bool,Error>{
    let hash=PasswordHash::new(hash)?;
    match Argon2::default().verify_password(password.as_bytes(), &hash){
        Ok(()) => Ok(true),
        Err(Error::PasswordInvalid) => Ok(false),
        Err(e) => Err(e),
    }
}

#[derive(Serialize,Deserialize)]
struct Claims{
    user_id: i64,
    exp: u64,
}

fn get_access_token(
    user_id: i64,
    secret: &[u8],
)-> Result<String,String>{
    let claim=Claims{user_id, exp: get_current_timestamp() + 3*60*60};
    let key=match EncodingKey::from_secret(secret){
        Ok(key)=> key,
        Err(_)=> return Err("Error getting key".into()),
    };
    match encode(&Header::default(), &claim,&key){
        Ok(token)=> Ok(token),
        Err(_)=> Err("Error Making Token".into()),
    }
}

pub fn validate_access_token(
    token: String,
    secret: &[u8],
    user_id: i64,
)-> Result<bool,String>{pub 
    let key=match DecodingKey::from_secret(secret){
        Ok(key)=> key,
        Err(_)=> return Err("Error getting key".into()), 
    };
    let token_id=match decode::<Claims>(token,&key,&Validation::new(Algorithm::HS256)){
        Ok(data)=> data.claims.user_id,
        Err(_)=> return Err("Error Decoding token".into()),
    };

    Ok(user_id==token_id)
}

fn get_refresh_token()-> Result<String,String>{
    let mut bytes = [0u8; 32];
    if let Err(_)=getrandom::fill(&mut bytes){
        return Err("Error Generating refresh token".into());
    }
    let refresh_token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    Ok(refresh_token)
}

pub fn issue_tokens(user_id: i64,secret: &[u8])->Result<tokens,String>{
    Ok(
    tokens{
        access_tokens: get_access_token(user_id, secret)?,
        refresh_tokens: get_refresh_token()?,
    }
    )
}
