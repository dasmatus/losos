import { getMe, getToken, subscribeAuth } from "@/lib/api";
import { getReach, subscribeReach } from "@/offline/reachability";
import { remembered } from "@/offline/remembered";

/* Whose notification history this page may show. A browser can be shared,
 * so each person signed in on it has a history of their own, and the spare
 * key has one too. */

function nameOf(user: string | null): string {
  return user === null ? "key" : `person:${user}`;
}

/** Null until the box has said who is here, and once they have signed out.
 *  With the box out of reach it is whoever the shell opens for. */
export function notificationOwner(): string | null {
  const me = getMe();
  if (me !== null) return nameOf(me.name);
  if (getToken() !== null) return nameOf(null);
  const last = getReach() === "offline" ? remembered() : null;
  return last === null ? null : nameOf(last.user);
}

/** Call `onChange` when the answer may be another one. */
export function followNotificationOwner(onChange: () => void): () => void {
  const stops = [subscribeAuth(onChange), subscribeReach(onChange)];
  return () => {
    for (const stop of stops) stop();
  };
}
