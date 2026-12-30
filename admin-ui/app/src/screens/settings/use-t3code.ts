import * as React from "react";
import { ApiError, isUnauthorized } from "@/lib/api";
import { getT3Code, getT3CodeEdge, T3CodeState, type T3Code, type T3CodeEdge } from "@/lib/t3code";
import { partRead, usePartRead } from "./box-read";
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

interface Seen {
  view: T3Code | null;
  edge: T3CodeEdge | null;
  /** The last question went unanswered: the box is busy or restarting. */
  unanswered: boolean;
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
  if (seen.unanswered || moving(seen)) return Poll.Every;
  return seen.edge === null ? null : Poll.Agents;
}

async function ask(last: Seen | undefined): Promise<Seen> {
  // Nobody is looking: the answer on screen will do until somebody is.
  if (document.hidden && last !== undefined) return { ...last };
  const view = await getT3Code();
  const runs = view !== null && view.machine !== null;
  return { view, edge: runs ? await getT3CodeEdge() : null, unanswered: false };
}

function closed(error: unknown): boolean {
  return isUnauthorized(error) || notPresent(error) || (error instanceof ApiError && error.status === 403);
}

export const t3codeRead = partRead<Seen>("t3code", {
  ask,
  refused: (error, last) =>
    closed(error)
      ? { view: null, edge: null, unanswered: false }
      : { view: last?.view ?? null, edge: last?.edge ?? null, unanswered: true },
  next: wait,
});

/** `applying` is true during a rebuild, after which the answer is another. */
export function useT3Code(applying: boolean): T3CodeData {
  const { state, refresh } = usePartRead(t3codeRead);

  const during = React.useRef(applying);
  React.useEffect(() => {
    if (during.current === applying) return;
    during.current = applying;
    refresh();
  }, [applying, refresh]);

  React.useEffect(() => {
    const look = () => {
      if (!document.hidden) refresh();
    };
    document.addEventListener("visibilitychange", look);
    return () => document.removeEventListener("visibilitychange", look);
  }, [refresh]);

  return { view: state?.view ?? null, edge: state?.edge ?? null, refresh };
}
