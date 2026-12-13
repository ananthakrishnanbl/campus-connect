//! HTTP layer: one typed function per server endpoint.
//! No Tauri types, no events and no local database writes in here.

pub mod auth;
pub mod chat;
mod client;
pub mod friends;
pub mod nearby;
pub mod users;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The short form of a user, used in lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSummary {
    pub id: Uuid,
    pub username: String,
    pub profile_pic: Option<String>,
}
