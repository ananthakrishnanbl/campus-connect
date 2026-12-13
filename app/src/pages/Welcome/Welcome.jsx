import { Link } from "react-router-dom";
import "./Welcome.css";

const PEOPLE = [
  { initials: "RP", x: 75, y: 110, fill: "#ee5b3c" },
  { initials: "MS", x: 226, y: 83, fill: "#f6b921" },
  { initials: "AM", x: 271, y: 161, fill: "#1b1b1b", text: "#fffdf6" },
  { initials: "FN", x: 101, y: 240, fill: "#bfd8cc" },
  { initials: "JT", x: 216, y: 240, fill: "#fffdf6" },
];

function Pin({ x, y }) {
  return (
    <g transform={`translate(${x - 12} ${y - 12})`} fill="none" stroke="#1b1b1b" strokeWidth="2.2">
      <path d="M12 22s7-6.2 7-12a7 7 0 10-14 0c0 5.8 7 12 7 12z" />
      <circle cx="12" cy="10" r="2.5" />
    </g>
  );
}

function Radar() {
  return (
    <svg className="welcome__radar" viewBox="0 0 320 284" aria-hidden="true">
      <defs>
        <linearGradient id="sweep" x1="0" y1="1" x2="1" y2="0">
          <stop offset="0" stopColor="#f6b921" stopOpacity="0.6" />
          <stop offset="1" stopColor="#f6b921" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d="M158 142H28A130 130 0 01113 20z" fill="url(#sweep)" />
      <g fill="none" stroke="#1b1b1b" strokeWidth="2" strokeDasharray="7 5">
        <circle cx="158" cy="142" r="130" />
        <circle cx="158" cy="142" r="88" />
      </g>
      <circle cx="158" cy="142" r="45" fill="none" stroke="#ee5b3c" strokeOpacity="0.6" strokeWidth="3" />
      <circle cx="161" cy="145" r="31" fill="#1b1b1b" />
      <circle cx="158" cy="142" r="31" fill="#f6b921" stroke="#1b1b1b" strokeWidth="2" />
      <Pin x={158} y={142} />

      {PEOPLE.map((p) => (
        <g key={p.initials}>
          <circle cx={p.x + 2} cy={p.y + 2} r="20" fill="#1b1b1b" />
          <circle cx={p.x} cy={p.y} r="20" fill={p.fill} stroke="#1b1b1b" strokeWidth="2" />
          <text x={p.x} y={p.y + 4.5} className="welcome__initials" fill={p.text ?? "#1b1b1b"}>
            {p.initials}
          </text>
        </g>
      ))}

      <rect x="7" y="19" width="130" height="33" fill="#1b1b1b" />
      <rect x="4" y="16" width="130" height="33" fill="#fffdf6" stroke="#1b1b1b" strokeWidth="2" />
      <text x="69" y="37" className="welcome__bubble">hey, you nearby?</text>

      <g transform="rotate(-4 266 45)">
        <rect x="230" y="31" width="72" height="28" fill="#f6b921" />
        <text x="266" y="51" className="welcome__distance">~200 m</text>
      </g>
    </svg>
  );
}

export default function Welcome() {
  return (
    <main className="page welcome">
      <header className="welcome__brand">
        <svg width="40" height="40" viewBox="0 0 40 40" aria-hidden="true">
          <circle cx="20" cy="20" r="18" fill="#f6b921" stroke="#1b1b1b" strokeWidth="2" />
          <Pin x={20} y={20} />
        </svg>
        Campus Connect
      </header>

      <Radar />

      <h1 className="welcome__title">
        Meet the
        <br />
        campus
        <br />
        around you.
      </h1>
      <p className="welcome__text">
        See friends within 1 km, chat, and post stories that vanish in 24 hours.
      </p>

      <nav className="welcome__actions">
        <Link to="/register" className="btn btn--primary">Create account</Link>
        <Link to="/login" className="btn btn--secondary">I already have an account</Link>
      </nav>
    </main>
  );
}
