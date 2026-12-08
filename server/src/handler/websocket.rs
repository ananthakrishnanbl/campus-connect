use axum::{extract::{State, WebSocketUpgrade}, response::Response};

use crate::{
    appstate::AppState, 
    extractor::AuthUser,
    websocket
};


pub async fn ws_upgrade(
    user: AuthUser,
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> Response{
    ws.max_message_size(16*1024)
    .on_upgrade(move |socket| 
        websocket::handle_ws(socket, user.id, state.clients)
    )
}