import { useCallback } from "react";
import { useAuth } from "./auth.jsx";
import { parseError, requiresLogin } from "./errors.js";

// Returns handle(e) -> { code, message }. A dead token also ends the session,
// so the route guard sends the user back to Welcome.
export function useHandleError() {
  const { endSession } = useAuth();
  return useCallback(
    (e) => {
      const err = parseError(e);
      if (requiresLogin(err)) endSession();
      return err;
    },
    [endSession],
  );
}
