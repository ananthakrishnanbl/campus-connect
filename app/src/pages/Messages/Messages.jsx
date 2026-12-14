/*
 * PLACEHOLDER: Messages (design screen 05)
 *
 * How to implement:
 * 1. Commands needed (not written yet), for example:
 *      list_chats() -> Vec<{ username, name, last_message, sent_at, unread }>
 *      chat_history(username, from), send_message(username, client_id, body)
 * 2. Rust owns the WebSocket. Forward incoming messages with app.emit("message", ..)
 *    and subscribe here with listen() from "@tauri-apps/api/event"
 *    (call the returned unlisten function on unmount).
 * 3. Add routes for the conversation, new chat and story screens.
 */
export default function Messages() {
  return (
    <main className="page">
      <h1 className="title">Messages</h1>
      <p className="soon">Your chats will show up here.</p>
    </main>
  );
}
