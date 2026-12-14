import { HashRouter, Navigate, Route, Routes } from "react-router-dom";

import "@fontsource/archivo-black";
import "@fontsource/dm-sans/400.css";
import "@fontsource/dm-sans/500.css";
import "@fontsource/dm-sans/700.css";
import "@fontsource/caveat/600.css";
import "./App.css";

import { AuthProvider, GuestOnly, RequireAuth } from "./auth.jsx";
import Welcome from "./pages/Welcome/Welcome.jsx";
import CreateAccount from "./pages/CreateAccount/CreateAccount.jsx";
import Login from "./pages/Login/Login.jsx";
import Dashboard from "./pages/Dashboard/Dashboard.jsx";
import Nearby from "./pages/Nearby/Nearby.jsx";
import Messages from "./pages/Messages/Messages.jsx";
import Search from "./pages/Search/Search.jsx";
import Profile from "./pages/Profile/Profile.jsx";
import Notifications from "./pages/Notifications/Notifications.jsx";

export default function App() {
  return (
    <AuthProvider>
      <HashRouter>
        <Routes>
          {/* Only for logged-out users */}
          <Route element={<GuestOnly />}>
            <Route path="/" element={<Welcome />} />
            <Route path="/register" element={<CreateAccount />} />
            <Route path="/login" element={<Login />} />
          </Route>

          {/* Only for logged-in users. Add new protected pages inside this block. */}
          <Route element={<RequireAuth />}>
            {/* Dashboard is the shell with the bottom bar; tabs render inside it. */}
            <Route path="/dashboard" element={<Dashboard />}>
              <Route index element={<Navigate to="nearby" replace />} />
              <Route path="nearby" element={<Nearby />} />
              <Route path="messages" element={<Messages />} />
              <Route path="search" element={<Search />} />
              <Route path="profile" element={<Profile />} />
            </Route>

            {/* Full-screen pages (no bottom bar) */}
            <Route path="/notifications" element={<Notifications />} />
          </Route>

          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </HashRouter>
    </AuthProvider>
  );
}