/*
 * PLACEHOLDER: Notifications (design screen 14)
 *
 * How to implement:
 * 1. All friend requests can already be paged with recieved_friend_requests
 *    (see pages/Search/Search.jsx), using the same "Load more" pattern.
 * 2. Accept / Decline need commands, for example respond_to_request(sender_id, accept).
 * 3. The other items (entered your area, new story, request accepted) need a
 *    notifications command or events emitted from the Rust WebSocket task.
 */
import { BackButton } from "../../components/Form.jsx";
import "../Dashboard/Dashboard.css";

export default function Notifications() {
  return (
    <main className="page">
      <BackButton />
      <h1 className="title">Notifications</h1>
      <p className="soon">Your notifications will show up here.</p>
    </main>
  );
}
