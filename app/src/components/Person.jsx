import Avatar from "./Avatar.jsx";
import "./Person.css";

// One row in a list of people. `wide` puts the buttons on their own line.
export default function Person({ name, avatarName, detail, picture, error, wide = false, children }) {
  return (
    <li className={wide ? "person person--wide" : "person"}>
      <Avatar name={avatarName} src={picture} />
      <div className="person__text">
        <strong>{name}</strong>
        <span>{detail}</span>
      </div>
      <div className="person__actions">{children}</div>
      {error && <p className="person__error" role="alert">{error}</p>}
    </li>
  );
}
