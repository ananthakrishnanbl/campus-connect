use serde::{Deserialize,Serialize};
use reqwest::Client;
use crate::errors::AppResult;

#[derive(Deserialize,Serialize)]
pub struct PendingRequest{
    pub sender_id: uuid::Uuid,
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
}

pub async fn pending_request(
    url: &str, 
    http: &Client, 
    from: i64,
    to: i64,
    token: &str,
)-> AppResult<Vec<PendingRequest>>{
    let response=http
        .get(format!("{url}/friendrequests"))
        .bearer_auth(token)
        .query(&[("from", from)])
        .query(&[("to", to)])
        .send()
        .await?;
    Ok(
        response.json().await?
    )
}

