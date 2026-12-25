import * as React from "react";
import { ApiError, isAbort, isUnauthorized } from "@/lib/api";
import { getT3Code, T3CodeState, type T3Code } from "@/lib/t3code";
import { notPresent } from "./http";

/* The T3 Code machines, asked for again every few seconds until all are
 * connected, and once each time the page is looked at again. Someone who may
 * not see them, or a box without them, gets null and is not told of an
 * error. */

enum Poll {
  Every = 4000,
}

export interface T3CodeData {
  view: T3Code | null;
  refresh: () => void;
}

/** Whether a machine may change by itself: the box starts a failed one again,
 *  and an unavailable one is there once Docker answers. */
function moving(view: T3Code | null): boolean {
  if (view === null || view.blocked !== null) return false;
  return view.machines.some(({ state }) => state !== T3CodeState.Ready);
}

function refused(error: unknown): boolean {
  return isUnauthorized(error) || notPresent(error) || (error instanceof ApiError && error.status === 403);
}

/** `applying` is true during a rebuild, after which the answer is another. */
export function useT3Code(enabled: boolean, applying: boolean): T3CodeData {
  const [view, setView] = React.useState<T3Code | null>(null);
  const [tick, setTick] = React.useState(0);
  const refresh = React.useCallback(() => setTick((n) => n + 1), []);

  React.useEffect(() => {
    if (!enabled) {
      setView(null);
      return;
    }
    if (document.hidden) return;
    const controller = new AbortController();
    let timer: number | undefined;
    const again = () => {
      timer = window.setTimeout(refresh, Poll.Every);
    };
    void (async () => {
      try {
        const now = await getT3Code({ signal: controller.signal });
        if (controller.signal.aborted) return;
        setView(now);
        if (moving(now)) again();
      } catch (error) {
        if (isAbort(error) || controller.signal.aborted) return;
        if (refused(error)) setView(null);
        // The box is busy or restarting: what was last seen stays.
        else again();
      }
    })();
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [enabled, applying, tick, refresh]);

  /* Both ways: hiding the page ends the waiting question, showing it asks. */
  React.useEffect(() => {
    document.addEventListener("visibilitychange", refresh);
    return () => document.removeEventListener("visibilitychange", refresh);
  }, [refresh]);

  return { view, refresh };
}
