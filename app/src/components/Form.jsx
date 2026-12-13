import { useId } from "react";
import { useLocation, useNavigate } from "react-router-dom";

export function BackButton() {
  const navigate = useNavigate();
  const location = useLocation();
  const goBack = () =>
    location.key === "default" ? navigate("/", { replace: true }) : navigate(-1);

  return (
    <button type="button" className="back" onClick={goBack}>
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" aria-hidden="true">
        <path d="M15 5l-7 7 7 7" />
      </svg>
      Back
    </button>
  );
}

export function Field({ label, error, multiline = false, children, ...props }) {
  const id = useId();
  const errorId = `${id}-error`;
  const Control = multiline ? "textarea" : "input";

  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <Control
        id={id}
        className="input"
        aria-invalid={Boolean(error)}
        aria-describedby={error ? errorId : undefined}
        {...props}
      />
      {children}
      {error && <p id={errorId} className="field__error">{error}</p>}
    </div>
  );
}

export function Alert({ message }) {
  if (!message) return null;
  return (
    <div className="alert" role="alert" ref={(el) => el?.scrollIntoView({ block: "nearest" })}>
      {message}
    </div>
  );
}
