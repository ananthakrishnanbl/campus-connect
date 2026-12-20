//! Keyring access only. No state, no network.
use tauri::AppHandle;
use tauri_plugin_keyring_store::KeyringExt;
use uuid::Uuid;

use crate::appstate::User;

const REFRESH_TOKEN_KEY: &str = "auth.refresh_token";
const USER_ID_KEY: &str = "auth.user_id";

pub fn save(app: &AppHandle, user: &User) {
    let store = &app.keyring().store;
    for (key, value) in [
        (REFRESH_TOKEN_KEY, user.tokens.refresh_tokens.to_string()),
        (USER_ID_KEY, user.id.to_string()),
    ] {
        if let Err(error) = store.set_password(key, &value) {
            tracing::error!(key, ?error, "keyring write failed");
        }
    }
}

pub fn load(app: &AppHandle) -> Option<(String, Uuid)> {
    let store = &app.keyring().store;
    let token = store.get_password(REFRESH_TOKEN_KEY).ok().flatten()?;
    let id = store
        .get_password(USER_ID_KEY)
        .ok()
        .flatten()
        .and_then(|id| Uuid::parse_str(&id).ok())?;
    Some((token, id))
}

pub fn clear(app: &AppHandle) {
    let store = &app.keyring().store;
    for key in [REFRESH_TOKEN_KEY, USER_ID_KEY] {
        if let Err(error) = store.delete(key) {
            tracing::error!(key, ?error, "keyring delete failed");
        }
    }
}
