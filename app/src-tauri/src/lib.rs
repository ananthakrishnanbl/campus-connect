mod api;
mod appstate;
mod commands;
mod config;
mod db;
mod errors;
mod services;
mod session;
mod websocket;

use tauri::{Emitter, Manager};

use crate::{appstate::AppState, config::Config};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_keyring_store::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let config = Config::load(app_data_dir)?;
            // Starts in `Auth::Loading` until `session::restore` finishes.
            let state = tauri::async_runtime::block_on(AppState::new(config))?;
            app.manage(state);

            // 1. Restore a saved session (keyring -> refresh -> session::begin).
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                session::restore(&handle).await;
            });

            // 2. Tell the UI when the server rejects our token.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<AppState>();
                loop {
                    state.session_expired.notified().await;
                    if let Err(error) = handle.emit("session-expired", ()) {
                        tracing::warn!(%error, "could not emit session-expired");
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth::is_authenticated,
            commands::auth::login,
            commands::auth::register,
            commands::auth::logout,
            commands::chats::send_chat,
            commands::chats::get_conversations,
            commands::chats::get_conversation_chats,
            commands::users::search_user,
            commands::friends::recieved_friend_requests,
            commands::friends::accept_friend_request,
            commands::friends::decline_friend_request,
            commands::friends::send_friend_request
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
