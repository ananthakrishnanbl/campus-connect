import { useCallback, useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import { useAuth } from "../../auth.jsx";
import { parseError, requiresLogin } from "../../errors.js";
import { Alert } from "../../components/Form.jsx";
import Avatar from "../../components/Avatar.jsx";
import "./Search.css";

const PAGE_SIZE = 10;
const REQUEST_PREVIEW = 3;
const DEBOUNCE_MS = 350;

// Turns an invoke() rejection into a message; a dead token ends the session.
function useErrorMessage() {
  const { endSession } = useAuth();
  return useCallback(
    (e) => {
      const err = parseError(e);
      if (requiresLogin(err)) endSession();
      return err.message;
    },
    [endSession],
  );
}

function Person({ name, detail, picture, children }) {
  return (
    <li className="person">
      <Avatar name={typeof name === "string" ? name : detail} src={picture} />
      <div className="person__text">
        <strong>{name}</strong>
        <span>{detail}</span>
      </div>
      <div className="person__actions">{children}</div>
    </li>
  );
}

/* ---------- Friend requests (last three) ---------- */

function FriendRequests() {
  const toMessage = useErrorMessage();
  const [requests, setRequests] = useState([]);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      // The spelling "recieved" matches the Rust command name.
      // The server is expected to return the newest requests first.
      const list = await invoke("recieved_friend_requests", { from: 0, to: REQUEST_PREVIEW });
      setRequests(list.slice(0, REQUEST_PREVIEW));
    } catch (e) {
      setError(toMessage(e));
    }
    setLoading(false);
  }, [toMessage]);

  useEffect(() => {
    load();
  }, [load]);

  return (
    <section>
      <h2 className="section-title">Friend requests</h2>
      {loading && <div className="spinner spinner--center" role="status" aria-label="Loading requests" />}
      {error && (
        <>
          <Alert message={error} />
          <button type="button" className="link" onClick={load}>Try again</button>
        </>
      )}
      {!loading && !error && requests.length === 0 && <p className="empty">No new requests.</p>}

      <ul className="people">
        {requests.map((r) => (
          <Person key={r.sender_id} name={r.name} detail={`@${r.username}`} picture={r.profile_pic}>
            {/*
              PLACEHOLDER: needs a command such as
                respond_to_request(sender_id: Uuid, accept: bool)
              On click: invoke("respond_to_request", { senderId: r.sender_id, accept: true }),
              disable both buttons while it runs, then call load() again.
            */}
            <button type="button" className="chip chip--coral" disabled>Accept</button>
            <button type="button" className="chip" disabled>Decline</button>
          </Person>
        ))}
      </ul>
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

function Relationship({ value }) {
  // Match these to the strings the server sends.
  const key = value.toLowerCase().replace(/[^a-z]/g, "");
  if (["friend", "friends", "accepted"].includes(key))
    return <span className="chip chip--yellow">✓ Friends</span>;
  if (["requestsent", "requested", "sent", "pending", "pendingsent"].includes(key))
    return <span className="chip chip--dashed">Requested</span>;
  if (["requestreceived", "received", "pendingreceived"].includes(key))
    return <span className="chip chip--dashed">Wants to add you</span>;
  if (["self", "you"].includes(key)) return <span className="chip chip--dashed">You</span>;
  /*
    PLACEHOLDER: needs a command such as send_friend_request(username: String)
    On click: invoke it, then change this result's relationship to "request_sent".
  */
  return <button type="button" className="chip chip--coral" disabled>Add</button>;
}

function SearchResults({ term }) {
  const toMessage = useErrorMessage();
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
        setError(toMessage(e));
      }
      busy.current = false;
      setLoading(false);
    },
    [term, toMessage],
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
          <Person
            key={u.username}
            name={u.name}
            picture={u.profile_pic}
            detail={<>@<Highlight text={u.username} term={term} /></>}
          >
            <Relationship value={u.relationship} />
          </Person>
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
