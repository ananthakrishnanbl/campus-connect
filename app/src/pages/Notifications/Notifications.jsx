/*
 * Notifications (design screen 14). For now it lists received friend requests,
 * 10 at a time.
 *
 * PLACEHOLDER for the other notification kinds (entered your area, new story,
 * request accepted): these need a notifications command, or events emitted from
 * the Rust WebSocket task and received here with listen() from
 * "@tauri-apps/api/event". Merge them into one list sorted by time.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useHandleError } from "../../useHandleError.js";
import { Alert, BackButton } from "../../components/Form.jsx";
import FriendRequestItem from "../../components/FriendRequestItem.jsx";

const PAGE_SIZE = 10;

export default function Notifications() {
  const handle = useHandleError();
  const [items, setItems] = useState([]);
  const [hasMore, setHasMore] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const busy = useRef(false);

  const load = useCallback(
    async (from) => {
      if (busy.current) return;
      busy.current = true;
      setLoading(true);
      setError("");
      try {
        // Rows from `from` up to (not including) `to`: 0-10, 10-20, ...
        const page = await invoke("recieved_friend_requests", { from, to: from + PAGE_SIZE });
        setItems((prev) => {
          const base = from === 0 ? [] : prev;
          const seen = new Set(base.map((r) => r.sender_id));
          return [...base, ...page.filter((r) => !seen.has(r.sender_id))];
        });
        setHasMore(page.length >= PAGE_SIZE);
      } catch (e) {
        setError(handle(e).message);
      }
      busy.current = false;
      setLoading(false);
    },
    [handle],
  );

  useEffect(() => {
    load(0);
  }, [load]);

  // A handled request leaves the server's list, so the next page starts at
  // items.length (not at the number of rows ever loaded).
  const remove = useCallback((senderId) => {
    setItems((prev) => prev.filter((r) => r.sender_id !== senderId));
  }, []);

  return (
    <main className="page">
      <BackButton />
      <h1 className="title">Notifications</h1>
      <p className="subtitle">Friend requests</p>

      <ul className="people" style={{ marginTop: 16 }}>
        {items.map((r) => (
          <FriendRequestItem key={r.sender_id} request={r} wide onResolved={remove} />
        ))}
      </ul>

      {loading && <div className="spinner spinner--center" role="status" aria-label="Loading" />}
      {!loading && !error && items.length === 0 && !hasMore && (
        <p className="empty">No friend requests right now.</p>
      )}
      {error && (
        <>
          <Alert message={error} />
          <button type="button" className="link" onClick={() => load(items.length)}>Try again</button>
        </>
      )}
      {hasMore && !loading && !error && (
        <button type="button" className="link" onClick={() => load(items.length)}>Show more</button>
      )}
    </main>
  );
}
