import { useAuth } from "../../auth.jsx";
import "./Dashboard.css";

export default function Dashboard() {
  const { user } = useAuth();

  return (
    <main className="page dashboard">
      <h1 className="title">Hello{user.username ? ` ${user.username}` : ""}!</h1>
    </main>
  );
}
