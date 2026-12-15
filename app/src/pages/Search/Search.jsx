import { useCallback, useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import { useHandleError } from "../../useHandleError.js";
import { Alert } from "../../components/Form.jsx";
import Person from "../../components/Person.jsx";
import FriendRequestItem from "../../components/FriendRequestItem.jsx";
import "./Search.css";

const PAGE_SIZE = 10;
const REQUEST_PREVIEW = 3;
const DEBOUNCE_MS = 350;

/* ---------- Friend requests (last three) ---------- */

function FriendRequests() {
  const handle = useHandleError();
  const [requests, setRequests] = useState([]);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      // The spelling "recieved" matches the Rust command name.
      const list = await invoke("recieved_friend_requests", { from: 0, to: REQUEST_PREVIEW });
      setRequests(list.slice(0, REQUEST_PREVIEW));
    } catch (e) {
      setError(handle(e).message);
    }
    setLoading(false);
  }, [handle]);

  useEffect(() => {
    load();
  }, [load]);

  return (
    <section>
      <h2 className="section-title">Friend requests</h2>
      {loading && requests.length === 0 && (
        <div className="spinner spinner--center" role="status" aria-label="Loading requests" />
      )}
      {error && (
        <>
          <Alert message={error} />
          <button type="button" className="link" onClick={load}>Try again</button>
        </>
      )}
      {!loading && !error && requests.length === 0 && <p className="empty">No new requests.</p>}

      <ul className="people">
        {requests.map((r) => (
          // After accepting or declining, fetch again so the next request moves up.
          <FriendRequestItem key={r.sender_id} request={r} onResolved={load} />
        ))}
      </ul>

      {requests.length >= REQUEST_PREVIEW && (
        <Link to="/notifications" className="link">See all requests</Link>
      )}
    </section>
  );
}

/* ---------- Search results ---------- */

function Highlight({ text, term }) {
  const start = text.toLowerCase().indexOf(term.toLowerCase());
  if (start < 0) return text;
  const end = start + term.length;
  return (
    <>
      {text.slice(0, start)}
      <mark>{text.slice(start, end)}</mark>
      {text.slice(end)}
    </>
  );
}

function ResultRow({ user, term, onRelationship }) {
  const handle = useHandleError();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  // UserSearchResult needs an `id` field for this to work (see the notes).
  const id = user.id ?? user.user_id;

  async function add() {
    if (busy || !id) return;
    setBusy(true);
    setError("");
    try {
      await invoke("send_friend_request", { friendId: id });
      onRelationship(user.username, "request_sent");
    } catch (e) {
      const err = handle(e);
      if (err.code === "friend_request_exists") onRelationship(user.username, "request_sent");
      else if (err.code === "already_friends") onRelationship(user.username, "friend");
      else setError(err.message);
    }
    setBusy(false);
  }

  let action;
  switch (user.relationship) {
    case "friend":
      action = <span className="chip chip--yellow">✓ Friends</span>;
      break;
    case "request_sent":
      action = <span className="chip chip--dashed">Requested</span>;
      break;
    case "request_received":
      // They already asked you. Accepting needs their id; a later improvement could
      // call accept_friend_request here instead of just showing a label.
      action = <span className="chip chip--dashed">Wants to add you</span>;
      break;
    default:
      action = (
        <button type="button" className="chip chip--coral" disabled={busy || !id} onClick={add}>
          {busy ? "…" : "Add"}
        </button>
      );
  }

  return (
    <Person
      name={<Highlight text={user.name} term={term} />}
      avatarName={user.name}
      picture={user.profile_pic}
      detail={<>@<Highlight text={user.username} term={term} /></>}
      error={error}
    >
      {action}
    </Person>
  );
}

function SearchResults({ term }) {
  const handle = useHandleError();
  const [state, setState] = useState({ results: [], from: 0, hasMore: false });
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(true);
  const active = useRef(true);
  const busy = useRef(false);

  const load = useCallback(
    async (from) => {
      if (busy.current) return;
      busy.current = true;
      setLoading(true);
      setError("");
      try {
        // `from` is the number of results to skip: 0, 10, 20 ...
        const page = await invoke("search_user", { from, pattern: term });
        if (!active.current) return; // the user has typed something else
        setState((prev) => {
          const old = from === 0 ? [] : prev.results;
          const seen = new Set(old.map((u) => u.username));
          return {
            results: [...old, ...page.filter((u) => !seen.has(u.username))],
            from: from + page.length,
            hasMore: page.length >= PAGE_SIZE,
          };
        });
      } catch (e) {
        if (!active.current) return;
        setError(handle(e).message);
      }
      busy.current = false;
      setLoading(false);
    },
    [term, handle],
  );

  useEffect(() => {
    active.current = true;
    busy.current = false;
    // Wait for a pause in typing before calling the server.
    const timer = setTimeout(() => load(0), DEBOUNCE_MS);
    return () => {
      active.current = false;
      clearTimeout(timer);
    };
  }, [load]);

  const setRelationship = useCallback((username, relationship) => {
    setState((s) => ({
      ...s,
      results: s.results.map((u) => (u.username === username ? { ...u, relationship } : u)),
    }));
  }, []);

  const { results, from, hasMore } = state;

  return (
    <section aria-live="polite">
      {results.length > 0 && (
        <h2 className="section-title">
          {results.length}
          {hasMore ? "+" : ""} {results.length === 1 ? "result" : "results"}
        </h2>
      )}

      <ul className="people">
        {results.map((u) => (
          <ResultRow key={u.username} user={u} term={term} onRelationship={setRelationship} />
        ))}
      </ul>

      {!loading && !error && results.length === 0 && <p className="empty">No one found for “{term}”.</p>}
      {loading && <div className="spinner spinner--center" role="status" aria-label="Searching" />}
      {error && (
        <>
          <Alert message={error} />
          <button type="button" className="link" onClick={() => load(from)}>Try again</button>
        </>
      )}
      {hasMore && !loading && !error && (
        <button type="button" className="link" onClick={() => load(from)}>Load more</button>
      )}
    </section>
  );
}

/* ---------- Page ---------- */

export default function Search() {
  const [query, setQuery] = useState("");
  const term = query.trim().replace(/^@/, "");

  return (
    <main className="page">
      <div className="search-bar">
        <div className="search-box">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
            <circle cx="11" cy="11" r="7" />
            <path d="M16 16l5 5" />
          </svg>
          <input
            type="text"
            enterKeyHint="search"
            aria-label="Search by name or username"
            placeholder="Search by name or username"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            maxLength={50}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
          />
          {query && (
            <button type="button" className="search-box__clear" onClick={() => setQuery("")} aria-label="Clear search">
              ✕
            </button>
          )}
        </div>

        {/* PLACEHOLDER: show an unread badge once there is a count command. */}
        <Link to="/notifications" className="bell" aria-label="Notifications">
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
            <path d="M6 16v-5a6 6 0 0112 0v5l2 2H4zM10 21h4" />
          </svg>
        </Link>
      </div>

      {term ? (
        // key: a new term starts with fresh results
        <SearchResults key={term} term={term} />
      ) : (
        <>
          <FriendRequests />

          {/*
            PLACEHOLDER: "Your friends". Needs list_friends(from, to).
            Show the first two with <Person>, plus a "See all" link to a new
            /friends route. Distances come from the nearby data.
          */}
          <h2 className="section-title">Your friends</h2>
          <p className="soon">Your friends will show up here.</p>

          {/*
            PLACEHOLDER: "People you may know". Needs friend_suggestions()
            returning users with a mutual-friend count.
          */}
          <h2 className="section-title">People you may know</h2>
          <p className="soon">Suggestions are coming soon.</p>
        </>
      )}
    </main>
  );
}
