/* An issue or a board in a document, kept live: read on mount, again every
 * half minute while the page is shown, and at once when it comes back to
 * the front. Every read is the signed-in person's own (LosOS Login's
 * cookie), so they see only what they may in LosOS Repos. */

import * as React from "react";
import { GitError } from "../../api";
import { useLoad, type Loaded } from "../../store";

/** How the reading went, for what the embed draws. */
export enum Reach {
  Loading = "loading",
  Shown = "shown",
  /** No such issue, or one this person may not see: nothing is said of it. */
  Hidden = "hidden",
  /** LosOS Repos did not answer (off on this box, or the network). */
  Down = "down",
}

export function reachOf<T>(l: Loaded<T>): Reach {
  if (l.error instanceof GitError && [401, 403, 404].includes(l.error.status)) return Reach.Hidden;
  if (l.error !== null) return l.data === null ? Reach.Down : Reach.Shown;
  return l.data === null ? Reach.Loading : Reach.Shown;
}

export function useLive<T>(load: (signal: AbortSignal) => Promise<T>, key: string, everyMs = 30_000): Loaded<T> {
  const loaded = useLoad(load, [key]);
  const { reload } = loaded;
  React.useEffect(() => {
    const again = () => {
      if (document.visibilityState === "visible") reload();
    };
    const timer = window.setInterval(again, everyMs);
    document.addEventListener("visibilitychange", again);
    window.addEventListener("focus", again);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", again);
      window.removeEventListener("focus", again);
    };
  }, [reload, everyMs]);
  return loaded;
}
