import { createContext, useCallback, useContext, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Navigate, Outlet } from "react-router-dom";
import { parseError, requiresLogin } from "./errors.js";

const AuthContext = createContext(null);
const CACHE_KEY = "cc.username";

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

  const check = useCallback(async () => {
    setStatus("loading");
    try {
      const result = await invoke("is_authenticated");
      if (result && typeof result === "object") {
        signIn(result); // Option<UserInfo>
      } else if (result === true) {
        signIn({ username: readCache() ?? "" }); // also works if it returns a bool
      } else {
        endSession();
      }
    } catch (e) {
      const err = parseError(e);
      if (requiresLogin(err)) {
        endSession();
      } else {
        setError(err.message);
        setStatus("failed");
      }
    }
  }, [signIn, endSession]);

  useEffect(() => {
    check();
  }, [check]);

  if (status === "loading") {
    return (
      <main className="page page--center" aria-busy="true">
        <div className="spinner" role="status" aria-label="Loading" />
      </main>
    );
  }

  if (status === "failed") {
    return (
      <main className="page page--center">
        <h1 className="title">Couldn't start</h1>
        <p className="subtitle" role="alert">{error}</p>
        <button className="btn btn--primary" onClick={check}>Try again</button>
      </main>
    );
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
