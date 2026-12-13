import { useState } from "react";
import { Link } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import { useAuth } from "../../auth.jsx";
import { parseError } from "../../errors.js";
import { Alert, BackButton, Field } from "../../components/Form.jsx";
import "./CreateAccount.css";

const BIO_LIMIT = 150;
const GENDERS = [
  { value: "female", label: "Female" },
  { value: "male", label: "Male" },
  { value: "other", label: "Other" },
  { value: "prefer_not_to_say", label: "Rather not say" },
];
const EMPTY = { name: "", username: "", email: "", password: "", gender: "", bio: "" };

// Keep these in line with the server's validation rules.
function validate(v) {
  const errors = {};
  if (!v.name) errors.name = "Enter your name.";
  if (!v.username) errors.username = "Choose a username.";
  else if (!/^[A-Za-z0-9_.]{3,30}$/.test(v.username))
    errors.username = "Use 3 to 30 letters, numbers, dots or underscores.";
  if (!v.email) errors.email = "Enter your campus email.";
  else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(v.email))
    errors.email = "Enter a valid email address.";
  if (v.password.length < 8) errors.password = "Use at least 8 characters.";
  if (!v.gender) errors.gender = "Pick one option.";
  if (!v.bio) errors.bio = "Write a short bio.";
  return errors;
}

export default function CreateAccount() {
  const { signIn } = useAuth();
  const [values, setValues] = useState(EMPTY);
  const [errors, setErrors] = useState({});
  const [formError, setFormError] = useState("");
  const [loading, setLoading] = useState(false);

  const bind = (key) => ({
    name: key,
    value: values[key],
    error: errors[key],
    onChange: (e) => {
      const { value } = e.target;
      setValues((v) => ({ ...v, [key]: value }));
      setErrors((x) => ({ ...x, [key]: undefined }));
      setFormError("");
    },
  });

  const focusFirst = (form, found) => {
    const first = Object.keys(EMPTY).find((key) => found[key]);
    const el = form.elements[first];
    (el instanceof RadioNodeList ? el[0] : el)?.focus();
  };

  async function handleSubmit(e) {
    e.preventDefault();
    if (loading) return;
    const form = e.currentTarget;
    const clean = {
      ...values,
      name: values.name.trim(),
      username: values.username.trim().replace(/^@/, ""),
      email: values.email.trim(),
      bio: values.bio.trim(),
    };
    const found = validate(clean);
    setErrors(found);
    setFormError("");
    if (Object.keys(found).length) {
      focusFirst(form, found);
      return;
    }

    setLoading(true);
    try {
      // Tauri expects camelCase keys: profile_pic in Rust is profilePic here.
      const user = await invoke("register", { ...clean, profilePic: null });
      signIn(user); // the route guard moves to the dashboard
    } catch (e) {
      const err = parseError(e);
      if (err.code === "email_taken") setErrors({ email: err.message });
      else if (err.code === "username_taken") setErrors({ username: err.message });
      else setFormError(err.message);
      setLoading(false);
    }
  }

  return (
    <main className="page">
      <BackButton />
      <h1 className="title">Create account</h1>
      <p className="subtitle">All fields are required.</p>

      <form className="form" onSubmit={handleSubmit} noValidate>
        <fieldset disabled={loading}>
          <Field label="Full name" placeholder="Your name" autoComplete="name" maxLength={60} {...bind("name")} />
          <Field label="Username" placeholder="@yourname" autoComplete="username" autoCapitalize="none" autoCorrect="off" spellCheck={false} maxLength={31} {...bind("username")} />
          <Field label="Campus email" type="email" inputMode="email" placeholder="you@college.edu" autoComplete="email" autoCapitalize="none" {...bind("email")} />
          <Field label="Password" type="password" placeholder="At least 8 characters" autoComplete="new-password" {...bind("password")} />

          <div className="field" role="radiogroup" aria-labelledby="gender-label">
            <span id="gender-label" className="field__label">Gender</span>
            <div className="gender">
              {GENDERS.map((g) => (
                <label key={g.value} className="gender__option">
                  <input
                    type="radio"
                    name="gender"
                    value={g.value}
                    checked={values.gender === g.value}
                    onChange={bind("gender").onChange}
                  />
                  <span>{g.label}</span>
                </label>
              ))}
            </div>
            {errors.gender && <p className="field__error">{errors.gender}</p>}
          </div>

          <div className="bio">
            <Field label="Bio" multiline rows={3} maxLength={BIO_LIMIT} placeholder="Tell your campus about you" {...bind("bio")}>
              <span className="bio__count">{values.bio.length} / {BIO_LIMIT}</span>
            </Field>
          </div>

          <Alert message={formError} />

          <button type="submit" className="btn btn--primary">
            {loading ? "Creating account…" : "Create account"}
          </button>
        </fieldset>
      </form>

      <p className="switch">
        Already have an account? <Link to="/login" replace>Log in</Link>
      </p>

      <p className="note">
        Your exact location is never shown.
        <br />
        Friends only see a rough distance.
      </p>
    </main>
  );
}
