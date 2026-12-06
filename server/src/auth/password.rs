use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier, Error},
    Argon2,
};

use crate::errors::{AppResult,AppError};

pub fn hash_password(
    password: &str
) -> AppResult<String>{
    Ok(
        Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string()
    )
}

pub fn verify_password(
    hashed: &str,
    password: &str,
)->AppResult<bool>{
    let hashed=PasswordHash::new(hashed)
        .map_err(|e| AppError::PasswordHash(format!("{e}")))?;
    match Argon2::default().verify_password(password.as_bytes(), &hashed){
        Ok(()) => Ok(true),
        Err(Error::PasswordInvalid) => Ok(false),
        Err(e)=> Err(e.into()),
    }
}