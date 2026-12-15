use serde::{Deserialize,Serialize};
use reqwest::Client;
use uuid::Uuid;
use crate::errors::AppResult;

#[derive(Deserialize,Serialize)]
pub struct UserSearchResult{
    pub id: Uuid,
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
    pub relationship: String,
}

pub async fn search_user(
    url: &str, 
    http: &Client, 
    from: i64, 
    token: &str, 
    pattern: &str
)->AppResult<Vec<UserSearchResult>>{
    let response=http
        .get(format!("{url}/search"))
        .bearer_auth(token)
        .query(&[("pattern", pattern)])
        .query(&[("from", from)])
        .send()
        .await?;
    Ok(
        response.json().await?
    )
}