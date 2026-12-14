import { useState } from "react";
import "./Avatar.css";

const COLORS = ["yellow", "coral", "mint", "card"];

export default function Avatar({ name, src }) {
  const [broken, setBroken] = useState(false);

  // Only web and data URLs load directly. For a file path on the phone, wrap it
  // with convertFileSrc() from "@tauri-apps/api/core" and enable the asset protocol.
  const usable = !broken && /^(https?:|data:image\/|asset:)/.test(src ?? "");

  const words = (name || "?").trim().split(/\s+/);
  const initials = (words[0][0] + (words.length > 1 ? words.at(-1)[0] : "")).toUpperCase();
  const color = COLORS[[...(name || "")].reduce((n, c) => n + c.charCodeAt(0), 0) % COLORS.length];

  return usable ? (
    <img className="avatar" src={src} alt="" onError={() => setBroken(true)} />
  ) : (
    <span className={`avatar avatar--${color}`} aria-hidden="true">{initials}</span>
  );
}
