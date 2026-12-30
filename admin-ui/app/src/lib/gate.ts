/* Which page a box shows: setup, the sign-in dialog or the shell. */

import * as React from "react";
import { getClaimState, hasToken, loadMe, subscribeAuth } from "@/lib/api";
import { remembered, subscribeRemembered } from "@/offline/remembered";

/* "unknown" is a real state and not a loading spinner's excuse: until lososd
 * has answered, showing either the wizard or the key prompt would be a guess,
 * and both guesses are bad. A returning owner flashed the setup wizard thinks
 * the box has been wiped. */
export type Gate = "unknown" | "setup" | "signin" | "open";

let peopleOnBox = true;

/** Whether anyone can sign in by name yet; false on a box set up before
 *  LosOS Login, whose owner makes the first account with the spare key. */
export function hasPeople(): boolean {
  return peopleOnBox;
}

/** Whether the box has an owner. An unreachable or older daemon is not an
 *  unclaimed box: the key prompt is harmless on one that is merely offline,
 *  whereas opening setup on a box that is actually owned is an invitation. */
async function askClaimed(signal: AbortSignal): Promise<boolean> {
  try {
    const state = await getClaimState({ signal });
    if (!signal.aborted) peopleOnBox = state.people !== false;
    return state.claimed;
  } catch {
    return true;
  }
}

export function useGate(): Gate {
  const signedIn = React.useSyncExternalStore(subscribeAuth, hasToken, () => false);
  const [claimed, setClaimed] = React.useState<boolean | null>(null);
  // A LosOS Login session is a cookie the page cannot see; the box is asked
  // who it names. Until that answers, the page does not know who is here.
  const [asked, setAsked] = React.useState(false);
  /* The box gave no answer at all: it is out of reach. */
  const [unreachable, setUnreachable] = React.useState(false);
  const who = React.useSyncExternalStore(subscribeRemembered, remembered, () => null);

  React.useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;
    const owned = askClaimed(signal);
    void owned.then((is) => {
      if (!signal.aborted) setClaimed(is);
    });
    void (async () => {
      // Nobody can be signed in on a box with no owner, so it is not asked.
      // Whoever was here before does not wait to hear that it has one.
      if (hasToken() || remembered() !== null || (await owned)) {
        await loadMe({ signal }).catch(() => {
          /* the claim decides what to show, unless someone was signed in
           * here before (offline mode). */
          if (!signal.aborted) setUnreachable(true);
        });
      }
      if (!signal.aborted) setAsked(true);
    })();
    return () => controller.abort();
  }, []);

  if (signedIn) return "open";
  if (claimed === null || !asked) return "unknown";
  // Offline mode: the box cannot be reached, and this browser remembers who
  // was signed in on it. The shell opens for them instead of a sign-in
  // dialog that cannot reach LosOS Login; the offline banner says so.
  if (unreachable && who !== null) return "open";
  return claimed ? "signin" : "setup";
}
