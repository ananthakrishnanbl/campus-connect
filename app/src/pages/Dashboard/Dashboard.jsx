import { NavLink, Outlet } from "react-router-dom";
import "./Dashboard.css";

const TABS = [
  {
    to: "nearby",
    label: "Nearby",
    icon: (
      <>
        <circle cx="12" cy="12" r="9" />
        <circle cx="12" cy="12" r="4" />
        <path d="M12 12l6-6" />
      </>
    ),
  },
  { to: "messages", label: "Messages", icon: <path d="M4 5h16v11H10l-5 4v-4H4z" /> },
  {
    to: "search",
    label: "Search",
    icon: (
      <>
        <circle cx="11" cy="11" r="7" />
        <path d="M16 16l5 5" />
      </>
    ),
  },
  {
    to: "profile",
    label: "Profile",
    icon: (
      <>
        <circle cx="12" cy="8" r="4" />
        <path d="M4 21c1-5 4-7 8-7s7 2 8 7" />
      </>
    ),
  },
];

export default function Dashboard() {
  return (
    <div className="shell">
      <Outlet />

      <nav className="tabs" aria-label="Main">
        {TABS.map((tab) => (
          // replace: the Android back button should not walk through old tabs
          <NavLink key={tab.to} to={tab.to} replace className="tabs__item">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
              {tab.icon}
            </svg>
            {tab.label}
          </NavLink>
        ))}
      </nav>
    </div>
  );
}
