import { useEffect, useState } from "react";
import "./SplashScreen.css";

const SLOW_AFTER_MS = 8000;

// Positions (%) match the radar on the Welcome screen (design page 01).
const PEOPLE = [
  { initials: "MS", tone: "yellow", x: 76.3, y: 28 },
  { initials: "AM", tone: "ink", x: 94, y: 58 },
  { initials: "JT", tone: "cream", x: 72.8, y: 88 },
  { initials: "FN", tone: "mint", x: 28.4, y: 88 },
  { initials: "RP", tone: "coral", x: 18.3, y: 38.4 },
];

function Pin() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4">
      <path d="M12 21s-7-6.2-7-11.5a7 7 0 0 1 14 0C19 14.8 12 21 12 21z" />
      <circle cx="12" cy="9.5" r="2.3" />
    </svg>
  );
}

export default function SplashScreen({ error, onRetry }) {
  const [slow, setSlow] = useState(false);

  useEffect(() => {
    if (error) return undefined;
    const timer = setTimeout(() => setSlow(true), SLOW_AFTER_MS);
    return () => clearTimeout(timer);
  }, [error]);

  return (
    <main className="splash" aria-busy={!error}>
      <div className="splash__radar" aria-hidden="true">
        <div className="splash__ring splash__ring--outer" />
        <div className="splash__ring splash__ring--inner" />
        {!error && <div className="splash__sweep" />}
        <div className="splash__pulse" />
        <div className="splash__center">
          <Pin />
        </div>

        {PEOPLE.map((p, i) => (
          <span
            key={p.initials}
            className={`splash__person splash__person--${p.tone}`}
            style={{ left: `${p.x}%`, top: `${p.y}%`, animationDelay: `${0.15 + i * 0.12}s` }}
          >
            {p.initials}
          </span>
        ))}

        <span className="splash__bubble">hey, you nearby?</span>
        <span className="splash__distance">~200 m</span>
      </div>

      <h1 className="splash__title">Campus Connect</h1>
      <p className="splash__tagline">Your campus, one km at a time.</p>

      <div className="splash__footer">
        {error ? (
          <div className="splash__error">
            <strong>Couldn't start</strong>
            <p role="alert">{error}</p>
            <button type="button" className="splash__retry" onClick={onRetry}>
              Try again
            </button>
          </div>
        ) : (
          <>
            <div className="splash__bar" aria-hidden="true">
              <span />
            </div>
            <p className="splash__status" role="status">
              {slow ? "Taking longer than usual…" : "Finding your campus…"}
            </p>
          </>
        )}
      </div>
    </main>
  );
}