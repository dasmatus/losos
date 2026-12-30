import * as React from "react";
import { hasToken, subscribeAuth } from "@/lib/api";
import { remembered, subscribeRemembered } from "@/offline/remembered";

/** Whether someone is signed in. Until the box has said who, that is whoever
 *  was signed in last: a refusal forgets them (App.tsx's gate). */
export function useSignedIn(): boolean {
  const known = React.useSyncExternalStore(subscribeAuth, hasToken, () => false);
  const last = React.useSyncExternalStore(subscribeRemembered, remembered, () => null);
  return known || last !== null;
}
