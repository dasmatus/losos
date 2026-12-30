/* Which page a box shows: setup, the sign-in dialog or the shell. */

import * as React from "react";
import { getClaimState, hasToken, loadMe, subscribeAuth } from "@/lib/api";
import { prepareScreen } from "@/lib/screens";
import { remembered, subscribeRemembered } from "@/offline/remembered";

/* "unknown" is only a browser nobody has signed in from: until lososd has
 * answered, showing either the wizard or the key prompt would be a guess, and
 * both guesses are bad. Where someone was signed in before, the shell opens
 * for them at once, and closes again if the box says their session is over. */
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
        try {
          const person = await loadMe({ signal });
          if (!signal.aborted && person !== null) void prepareScreen(window.location.pathname + window.location.search);
        } catch {
          /* the claim decides what to show, unless someone was signed in
           * here before (offline mode). */
          if (!signal.aborted) setUnreachable(true);
        }
      }
      if (!signal.aborted) setAsked(true);
    })();
    return () => controller.abort();
  }, []);

  if (signedIn) return "open";
  // The box has not said otherwise yet. Until LosOS Login names someone, no
  // question of the page's goes to the box (lib/session.ts).
  if (!asked && claimed !== false && who !== null) return "open";
  // Setup too waits for that answer: once begun, only the wizard ends it.
  if (claimed === null || !asked) return "unknown";
  // Offline mode: the box cannot be reached, and this browser remembers who
  // was signed in on it. The shell opens for them instead of a sign-in
  // dialog that cannot reach LosOS Login; the offline banner says so.
  if (unreachable && who !== null) return "open";
  return claimed ? "signin" : "setup";
}
