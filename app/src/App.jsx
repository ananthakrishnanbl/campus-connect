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
            <Route path="/dashboard" element={<Dashboard />} />
          </Route>

          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </HashRouter>
    </AuthProvider>
  );
}
