mod api;
mod appstate;
mod commands;
mod config;
mod errors;
mod websocket;

use tauri::{Emitter, Manager};
use tauri_plugin_keyring_store::KeyringExt;
use uuid::Uuid;

use crate::{
    appstate::{AppState, Auth},
    config::Config,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_keyring_store::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let config = Config::load(app_data_dir)?;
            // Starts in `Auth::Loading` until the restore below finishes.
            let state = tauri::async_runtime::block_on(AppState::new(config))?;
            app.manage(state);

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<AppState>();
                let store = &handle.keyring().store;

                let refresh_token = store.get_password("auth.refresh_token").ok().flatten();
                let user_id = store
                    .get_password("auth.user_id")
                    .ok()
                    .flatten()
                    .and_then(|id| Uuid::parse_str(&id).ok());

                match (refresh_token, user_id) {
                    (Some(token), Some(id)) => {
                        if let Err(error) =
                            commands::auth::authenticate(&handle, &state, token, id).await
                        {
                            tracing::warn!(%error, "could not restore session");
                        }
                    }
                    _ => *state.auth.write().await = Auth::LoggedOut,
                }
            });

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
            commands::users::search_user,
            commands::friends::recieved_friend_requests,
            commands::friends::accept_friend_request,
            commands::friends::decline_friend_request,
            commands::friends::send_friend_request
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}