//! Send my location and fetch users within the radius.
//! The server does the distance check; other users' coordinates never arrive here.

use reqwest::Method;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::client;
use crate::{appstate::AppState, error::AppResult};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
    /// In metres.
    pub accuracy: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearbyUser {
    pub id: Uuid,
    pub username: String,
    pub name: String,
    pub profile_pic: Option<String>,
}

pub async fn send_location(state: &AppState, location: Location) -> AppResult<()> {
    let request = client::request(state, Method::PUT, &["location"])?.json(&location);
    client::send(state, request).await?;
    Ok(())
}

pub async fn nearby_users(state: &AppState) -> AppResult<Vec<NearbyUser>> {
    let request = client::request(state, Method::GET, &["nearby"])?;
    client::json(client::send(state, request).await?).await
}
