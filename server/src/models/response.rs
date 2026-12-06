use serde::{Serialize};

#[derive(Serialize)]
pub struct Tokens{
    pub access_tokens: String,
    pub refresh_tokens: String
}