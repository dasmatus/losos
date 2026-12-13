import * as React from "react";
import {
  hasToken,
  subscribeAuth,
  watchEdge,
  type EdgeResponse,
} from "@/lib/api";

/* The edge gateways, as the box last saw them.
 *
 * lososd looks for an edge gateway every few seconds on the LAN (DNS-SD)
 * and, only when the owner set one, at an opt-in registrar. GET /api/edge
 * is its latest answer, including `discovery` (searching, found, or none,
 * with when it last looked) and the full `edges` list. GET /api/edge/watch
 * pushes a new document when a gateway appears or vanishes; this hook
 * follows that stream, and polls GET /api/edge when the stream is missing
 * (the tests' catch-all). The Mesh pane draws the animated search and the
 * Wi-Fi-style list from that, never from a baked-in host.
 *
 * The two sharing switches also read it, because the daemon refuses to
 * turn sharing on without one (a 409 with `edgeRequired`, or `edgeless`
 * on a box built with no edge): a switch that is going to be refused should
 * say so before it is touched, in the same words the refusal would use. */

export type EdgeState =
  | { kind: "loading" }
  | { kind: "known"; edge: EdgeResponse }
  | { kind: "failed"; message: string };

export interface EdgeView {
  state: EdgeState;
  /** `null` until the first answer; then the box's reading. */
  edge: EdgeResponse | null;
  /** False only when the box has answered and found nothing. Before the
   *  first answer the switches stay usable: the daemon is the gate, and a
   *  pane that greys everything while loading reads as broken. */
  blocked: boolean;
  refresh: () => void;
}

function describe(error: unknown): string {
  if (error instanceof Error && error.message.length > 0) return error.message;
  return "HTTP";
}

export function useEdge(): EdgeView {
  const signedIn = React.useSyncExternalStore(subscribeAuth, hasToken, () => false);
  const [state, setState] = React.useState<EdgeState>({ kind: "loading" });
  const [tick, setTick] = React.useState(0);

  React.useEffect(() => {
    if (!signedIn) {
      setState({ kind: "loading" });
      return;
    }
    const controller = new AbortController();
    watchEdge(
      (edge) => setState({ kind: "known", edge }),
      (error) => setState({ kind: "failed", message: describe(error) }),
      controller.signal,
    );
    return () => controller.abort();
  }, [signedIn, tick]);

  const refresh = React.useCallback(() => setTick((n) => n + 1), []);
  const edge = state.kind === "known" ? state.edge : null;
  return { state, edge, blocked: edge !== null && !edge.reachable, refresh };
}
