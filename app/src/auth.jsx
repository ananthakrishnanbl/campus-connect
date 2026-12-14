import { createContext, useCallback, useContext, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Navigate, Outlet } from "react-router-dom";
import { parseError } from "./errors.js";
import SplashScreen from "./SplashScreen.jsx";

const AuthContext = createContext(null);
const CACHE_KEY = "cc.username";
const MIN_SPLASH_MS = 900; // stops the splash from just flashing past
const POLL_MS = 500;

function readCache() {
  try {
    return localStorage.getItem(CACHE_KEY);
  } catch {
    return null;
  }
}

function writeCache(username) {
  try {
    if (username) localStorage.setItem(CACHE_KEY, username);
    else localStorage.removeItem(CACHE_KEY);
  } catch {
    // Storage is only a convenience here.
  }
}

export function AuthProvider({ children }) {
  const [status, setStatus] = useState("loading"); // loading | ready | failed
  const [user, setUser] = useState(null);
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0); // bumped by "Try again"
  const [splashDone, setSplashDone] = useState(false);

  const signIn = useCallback((info) => {
    writeCache(info.username);
    setUser(info);
    setStatus("ready");
  }, []);

  // Clears the frontend state only. Call it when a command says the token is bad.
  const endSession = useCallback(() => {
    writeCache(null);
    setUser(null);
    setStatus("ready");
  }, []);

  // Rust restores the session in the background. Listen for its events, and also
  // ask for the current status in case an event fired before we were listening.
  useEffect(() => {
    let cancelled = false;
    let settled = false; // true once we know whether the user is logged in
    let timer;
    let unlisteners = [];

    const loggedIn = (info) => {
      settled = true;
      clearTimeout(timer);
      signIn(info?.username ? info : { username: readCache() ?? "" });
    };

    const loggedOut = () => {
      settled = true;
      clearTimeout(timer);
      endSession();
    };

    const fail = (e) => {
      if (cancelled || settled) return;
      setError(parseError(e).message);
      setStatus("failed");
    };

    const poll = async () => {
      try {
        const result = await invoke("is_authenticated");
        if (cancelled || settled) return;
        if (result === "logged-in") loggedIn();
        else if (result === "not-logged-in") loggedOut();
        else timer = setTimeout(poll, POLL_MS); // "loading"
      } catch (e) {
        fail(e);
      }
    };

    const start = async () => {
      setStatus("loading");
      try {
        const results = await Promise.allSettled([
          listen("authenticated", (event) => loggedIn(event.payload)),
          listen("not-authenticated", loggedOut),
          listen("session-expired", loggedOut),
        ]);
        const registered = results.filter((r) => r.status === "fulfilled").map((r) => r.value);
        if (cancelled) {
          registered.forEach((unlisten) => unlisten());
          return;
        }
        unlisteners = registered;
        const rejected = results.find((r) => r.status === "rejected");
        if (rejected) throw rejected.reason;
        await poll();
      } catch (e) {
        fail(e);
      }
    };

    start();

    return () => {
      cancelled = true;
      clearTimeout(timer);
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, [attempt, signIn, endSession]);

  useEffect(() => {
    const id = setTimeout(() => setSplashDone(true), MIN_SPLASH_MS);
    return () => clearTimeout(id);
  }, []);

  const retry = () => {
    setStatus("loading");
    setAttempt((n) => n + 1);
  };

  if (status === "failed") {
    return <SplashScreen error={error} onRetry={retry} />;
  }

  if (status === "loading" || !splashDone) {
    return <SplashScreen />;
  }

  return (
    <AuthContext.Provider value={{ user, signIn, endSession }}>
      {children}
    </AuthContext.Provider>
  );
}

export function useAuth() {
  return useContext(AuthContext);
}

export function RequireAuth() {
  const { user } = useAuth();
  return user ? <Outlet /> : <Navigate to="/" replace />;
}

export function GuestOnly() {
  const { user } = useAuth();
  return user ? <Navigate to="/dashboard" replace /> : <Outlet />;
}