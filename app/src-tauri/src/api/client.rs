use reqwest::Client;
use serde::{de::DeserializeOwned, Serialize};

use crate::errors::{self, AppResult};

/// One place that knows the base url, runs `errors::check` and adds the Bearer header.
#[derive(Clone)]
pub struct ApiClient {
    base_url: String,
    http: Client,
}

impl ApiClient {
    pub fn new(base_url: String, http: Client) -> Self {
        Self { base_url, http }
    }

    /// `http://host` -> `ws://host/ws`
    pub fn ws_url(&self) -> String {
        self.base_url.replacen("http", "ws", 1) + "/ws"
    }

    pub async fn get<T, Q>(&self, path: &str, token: Option<&str>, query: &Q) -> AppResult<T>
    where
        T: DeserializeOwned,
        Q: Serialize + ?Sized,
    {
        let mut req = self.http.get(format!("{}{}", self.base_url, path)).query(query);
        if let Some(token) = token {
            req = req.bearer_auth(token);
        }
        let res = errors::check(req.send().await?).await?;
        Ok(res.json().await?)
    }

    pub async fn post<T, B>(&self, path: &str, token: Option<&str>, body: &B) -> AppResult<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let mut req = self.http.post(format!("{}{}", self.base_url, path)).json(body);
        if let Some(token) = token {
            req = req.bearer_auth(token);
        }
        let res = errors::check(req.send().await?).await?;
        Ok(res.json().await?)
    }
}
