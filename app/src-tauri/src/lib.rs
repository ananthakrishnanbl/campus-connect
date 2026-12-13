mod errors;
mod config;
mod appstate;
mod api;
mod commands;

use tauri::{Emitter, Manager};

use crate::{appstate::AppState, config::Config};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let config = Config::load(app_data_dir)?;
            // Starts logged out: `session` is `None` and no WebSocket is opened.
            let state = tauri::async_runtime::block_on(AppState::new(config))?;
            app.manage(state);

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
            commands::auth::register
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}