use std::{path::PathBuf, time::Duration};

use url::Url;

use crate::errors::{AppError, AppResult};

const SERVER_URL: &str = "http://192.168.1.40:3000";

#[derive(Debug, Clone)]
pub struct Config {
    pub http_url: String,
    pub ws_url: String,

    pub connect_timeout: Duration,
    pub request_timeout: Duration,

    pub heartbeat_interval: Duration,
    pub reconnect_initial_delay: Duration,
    pub reconnect_max_delay: Duration,

    pub location_publish_interval: Duration,

    pub app_data_dir: PathBuf,
}

impl Config {
    pub fn load(app_data_dir: PathBuf) -> AppResult<Self> {
        let http = Url::parse(SERVER_URL)?;

        let ws_scheme = match http.scheme() {
            "http" => "ws",
            "https" => "wss",
            other => return Err(AppError::config(format!("unsupported URL scheme: {other}"))),
        };
        let mut ws = http.join("/ws")?;
        ws.set_scheme(ws_scheme)
            .map_err(|_| AppError::config("could not build the WebSocket URL"))?;

        Ok(Self {
            http_url: http.as_str().trim_end_matches('/').to_owned(),
            ws_url: ws.into(),
            connect_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(30),
            heartbeat_interval: Duration::from_secs(25),
            reconnect_initial_delay: Duration::from_secs(1),
            reconnect_max_delay: Duration::from_secs(30),
            location_publish_interval: Duration::from_secs(60),
            app_data_dir,
        })
    }
}
