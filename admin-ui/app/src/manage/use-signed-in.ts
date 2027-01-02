import * as React from "react";
import { getToken, subscribeAuth } from "@/lib/api";

/** Whether this tab holds a session or the manage key. */
export function useSignedIn(): boolean {
  return React.useSyncExternalStore(subscribeAuth, () => getToken() !== null);
}
