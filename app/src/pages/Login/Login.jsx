import { useState } from "react";
import { Link } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import { useAuth } from "../../auth.jsx";
import { parseError } from "../../errors.js";
import { Alert, BackButton, Field } from "../../components/Form.jsx";
import "./Login.css";

export default function Login() {
  const { signIn } = useAuth();
  const [identifier, setIdentifier] = useState("");
  const [password, setPassword] = useState("");
  const [errors, setErrors] = useState({});
  const [formError, setFormError] = useState("");
  const [loading, setLoading] = useState(false);

  const change = (key, setter) => (e) => {
    setter(e.target.value);
    setErrors((x) => ({ ...x, [key]: undefined }));
    setFormError("");
  };

  async function handleSubmit(e) {
    e.preventDefault();
    if (loading) return;
    const id = identifier.trim().replace(/^@/, "");
    const found = {};
    if (!id) found.identifier = "Enter your email or username.";
    if (!password) found.password = "Enter your password.";
    setErrors(found);
    setFormError("");
    if (Object.keys(found).length) return;

    setLoading(true);
    try {
      const isEmail = id.includes("@");
      const user = await invoke("login", {
        username: isEmail ? null : id,
        email: isEmail ? id : null,
        password,
      });
      signIn(user); // the route guard moves to the dashboard
    } catch (e) {
      setFormError(parseError(e).message);
      setLoading(false);
    }
  }

  return (
    <main className="page">
      <BackButton />
      <h1 className="title">Welcome back</h1>
      <p className="subtitle">Log in to see who is nearby.</p>

      <div className="greeting">
        <strong>Good to see you again</strong>
        <span>Your campus is just one log in away</span>
      </div>

      <form className="form" onSubmit={handleSubmit} noValidate>
        <fieldset disabled={loading}>
          <Field
            label="Email or username"
            placeholder="you@college.edu"
            autoComplete="username"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            value={identifier}
            error={errors.identifier}
            onChange={change("identifier", setIdentifier)}
          />
          <Field
            label="Password"
            type="password"
            placeholder="Your password"
            autoComplete="current-password"
            value={password}
            error={errors.password}
            onChange={change("password", setPassword)}
          />

          <Alert message={formError} />

          <button type="submit" className="btn btn--primary">
            {loading ? "Logging in…" : "Log in"}
          </button>
        </fieldset>
      </form>

      <p className="switch">
        New here? <Link to="/register" replace>Create account</Link>
      </p>

      <p className="slogan">
        Your campus,
        <br />
        one km at
        <br />
        a time.
      </p>
    </main>
  );
}
