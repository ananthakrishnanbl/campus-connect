use serde::{Deserialize,Serialize};
use reqwest::Client;
use uuid::Uuid;
use crate::errors::{self,AppResult};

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

#[derive(Deserialize, Serialize)]
pub struct AcceptedFriend {
    pub friend_id: Uuid,
    pub status: String,
    pub name: String,
    pub username: String,
    pub profile_pic: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct DeclinedRequest {
    pub sender_id: Uuid,
    pub status: String,
}

#[derive(Deserialize, Serialize)]
pub struct RequestSent {
    pub sender_id: Uuid,
    pub receiver_id: Uuid,
    pub status: String,
}

pub async fn accept_request(
    url: &str,
    http: &Client,
    sender_id: Uuid,
    token: &str,
) -> AppResult<AcceptedFriend> {
    let response = http
        .post(format!("{url}/friendrequests/{sender_id}/accept"))
        .bearer_auth(token)
        .send()
        .await?;
    let response = errors::check(response).await?;
    Ok(response.json().await?)
}

pub async fn decline_request(
    url: &str,
    http: &Client,
    sender_id: Uuid,
    token: &str,
) -> AppResult<DeclinedRequest> {
    let response = http
        .post(format!("{url}/friendrequests/{sender_id}/decline"))
        .bearer_auth(token)
        .send()
        .await?;
    let response = errors::check(response).await?;
    Ok(response.json().await?)
}

pub async fn send_request(
    url: &str,
    http: &Client,
    friend_id: Uuid,
    token: &str,
) -> AppResult<RequestSent> {
    let response = http
        .post(format!("{url}/friendrequests/{friend_id}/send"))
        .bearer_auth(token)
        .send()
        .await?;
    let response = errors::check(response).await?;
    Ok(response.json().await?)
}
