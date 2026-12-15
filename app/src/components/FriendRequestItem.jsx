import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useHandleError } from "../useHandleError.js";
import Person from "./Person.jsx";

// A received friend request with Accept and Decline.
// `onResolved(senderId)` is called once the server has handled it (or says it is gone).
export default function FriendRequestItem({ request, wide = false, onResolved }) {
  const handle = useHandleError();
  const [busy, setBusy] = useState(null); // "accept" | "decline" | null
  const [error, setError] = useState("");

  async function respond(accept) {
    if (busy) return;
    setBusy(accept ? "accept" : "decline");
    setError("");
    try {
      // Tauri turns sender_id into senderId on the JavaScript side.
      await invoke(accept ? "accept_friend_request" : "decline_friend_request", {
        senderId: request.sender_id,
      });
      onResolved(request.sender_id);
    } catch (e) {
      const err = handle(e);
      if (err.code === "request_not_pending" || err.code === "not_found") {
        onResolved(request.sender_id); // someone already dealt with it: drop the row
      } else {
        setError(err.message);
        setBusy(null);
      }
    }
  }

  return (
    <Person
      wide={wide}
      name={request.name}
      avatarName={request.name}
      detail={wide ? `@${request.username} · sent you a friend request` : `@${request.username}`}
      picture={request.profile_pic}
      error={error}
    >
      <button type="button" className="chip chip--coral" disabled={Boolean(busy)} onClick={() => respond(true)}>
        {busy === "accept" ? "…" : "Accept"}
      </button>
      <button type="button" className="chip" disabled={Boolean(busy)} onClick={() => respond(false)}>
        {busy === "decline" ? "…" : "Decline"}
      </button>
    </Person>
  );
}
