//! App behaviour. Calls `db` and `api`, emits events to the UI.
//! Used by `commands` (user actions) and `websocket::handlers` (server events).
pub mod chats;
pub mod friends;
