import * as React from "react";
import { ApiError, isAbort, isUnauthorized } from "@/lib/api";
import { getT3Code, getT3CodeEdge, T3CodeState, type T3Code, type T3CodeEdge } from "@/lib/t3code";
import { notPresent } from "./http";

/* The T3 Code machine and the T3 Code on the edge, asked for again every few
 * seconds until both are ready, then less often, since agents come and go,
 * and once each time the page is looked at again. Someone who may not see
 * them, or a box without them, gets null and is not told of an error. */

enum Poll {
  Every = 4000,
  Agents = 15000,
}

export interface T3CodeData {
  view: T3Code | null;
  /** Null while no machine is set to run, and until the first answer. */
  edge: T3CodeEdge | null;
  refresh: () => void;
}

type Seen = Omit<T3CodeData, "refresh">;

class Nothing {
  private static readonly none: Seen = { view: null, edge: null };

  /** The same object every time, so setting it again draws nothing. */
  static seen(): Seen {
    return Nothing.none;
  }
}

/** Whether a machine may change by itself: the box starts a failed one again,
 *  and an unavailable one is there once Docker answers. */
function moving({ view, edge }: Seen): boolean {
  const machine = view?.machine ?? null;
  if (machine === null) return false;
  if (edge?.away === null && edge.state !== T3CodeState.Ready) return true;
  return machine.state !== T3CodeState.Ready;
}

/** When to ask again, or null for not by itself. */
function wait(seen: Seen): number | null {
  if (moving(seen)) return Poll.Every;
  return seen.edge === null ? null : Poll.Agents;
}

async function ask(signal: AbortSignal): Promise<Seen> {
  const view = await getT3Code({ signal });
  const runs = view !== null && view.machine !== null;
  return { view, edge: runs ? await getT3CodeEdge({ signal }) : null };
}

function refused(error: unknown): boolean {
  return isUnauthorized(error) || notPresent(error) || (error instanceof ApiError && error.status === 403);
}

/** `applying` is true during a rebuild, after which the answer is another. */
export function useT3Code(enabled: boolean, applying: boolean): T3CodeData {
  const [seen, setSeen] = React.useState<Seen>(Nothing.seen());
  const [tick, setTick] = React.useState(0);
  const refresh = React.useCallback(() => setTick((n) => n + 1), []);

  React.useEffect(() => {
    if (!enabled) {
      setSeen(Nothing.seen());
      return;
    }
    if (document.hidden) return;
    const controller = new AbortController();
    let timer: number | undefined;
    const again = (after: number) => {
      timer = window.setTimeout(refresh, after);
    };
    void (async () => {
      try {
        const now = await ask(controller.signal);
        if (controller.signal.aborted) return;
        setSeen(now);
        const after = wait(now);
        if (after !== null) again(after);
      } catch (error) {
        if (isAbort(error) || controller.signal.aborted) return;
        if (refused(error)) setSeen(Nothing.seen());
        // The box is busy or restarting: what was last seen stays.
        else again(Poll.Every);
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

  return { ...seen, refresh };
}
