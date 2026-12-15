// Turns whatever invoke() rejects with into { code, message }.

const MESSAGES = {
  invalid_credentials: "Wrong email, username or password.",
  email_taken: "This email is already registered.",
  username_taken: "This username is already taken.",
  missing_token: "Please log in again.",
  invalid_token: "Please log in again.",
  token_expired: "Your session expired. Please log in again.",
  forbidden: "You are not allowed to do this.",
  not_found: "That could not be found. It may have been removed.",
  request_not_pending: "This request is no longer pending.",
  friend_request_exists: "A friend request already exists.",
  already_friends: "You are already friends.",
  self_request: "You cannot send a request to yourself.",
  blocked: "You cannot do this with this person.",
  rate_limited: "Too many attempts. Wait a moment and try again.",
  payload_too_large: "That is too large to send.",
  internal_error: "Something went wrong on our side. Try again.",
  network_error: "Can't reach the server. Check your internet connection.",
  timeout: "The server took too long to respond. Try again.",
  connection_closed: "Connection lost. Try again.",
  invalid_response: "Unexpected response from the server.",
  secure_storage: "Couldn't access secure storage on this phone.",
  config: "The app is set up incorrectly.",
  client_internal: "Something went wrong in the app.",
};

export function parseError(e) {
  if (e && typeof e === "object" && typeof e.code === "string") {
    const message =
      MESSAGES[e.code] ?? tidy(e.message) ?? MESSAGES.client_internal;
    return { code: e.code, message };
  }
  // A string means Tauri itself failed (unknown command, bad arguments, panic).
  console.error(e);
  return { code: "client_internal", message: MESSAGES.client_internal };
}

// "validation failed: name is too short" -> "Name is too short"
function tidy(message) {
  if (!message) return null;
  const text = message.replace(/^(validation failed|bad request):\s*/i, "");
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export function requiresLogin(err) {
  return ["missing_token", "invalid_token", "token_expired"].includes(err.code);
}
