import * as React from "react";
import {
  getApps,
  through,
  type AppsResponse,
  type InstalledApp,
} from "@/lib/api";
import { BoxVia } from "@/lib/box-via";
import { failed, partRead, usePartRead, type BoxRead } from "./box-read";
import { useRemoveApp } from "./use-remove-app";

/* The apps the owner installed, and what they can do to one: remove it.
 *
 * An install is a job on the box that fetches the app's images and waits
 * for it to start, which takes as long as the download does. The pane asks
 * again while any app is installing or being removed, and stops once they
 * all settle. */

export type InstalledState =
  | { kind: "unavailable" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; apps: InstalledApp[] };

export interface InstalledApps {
  /** Null while the box has not said. */
  state: InstalledState | null;
  refresh: () => void;
  remove: (release: string) => Promise<boolean>;
}

const SETTLING_POLL_MS = 4_000;

function fromResponse(reply: AppsResponse): InstalledState {
  return reply.available
    ? { kind: "ready", apps: reply.apps }
    : { kind: "unavailable" };
}

/** The box's own apps, or on an edge's page those of the box behind `via`,
 *  which may be out of reach: the rest of its page does not wait for them. */
export const appsRead = (via: string | null = null): BoxRead<InstalledState> => partRead<InstalledState>(`apps ${via ?? ""}`, {
  ask: async () => fromResponse(await through(via, () => getApps())),
  refused: failed,
  next: (state) =>
    state.kind === "ready" && state.apps.some((app) => app.phase === "installing" || app.phase === "removing")
      ? SETTLING_POLL_MS
      : null,
});

export function useInstalledApps(): InstalledApps {
  const via = React.useContext(BoxVia);
  const { state, refresh } = usePartRead(appsRead(via));
  const remove = useRemoveApp(refresh);
  return { state, refresh, remove };
}
