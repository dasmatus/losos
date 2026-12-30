import * as React from "react";
import {
  getApps,
  isAbort,
  isUnauthorized,
  postAppRemove,
  through,
  type AppsResponse,
  type InstalledApp,
} from "@/lib/api";
import { toast } from "@/components/ui/toast";
import { t } from "@/lib/i18n";
import { BoxVia } from "@/lib/box-via";
import { failed, pageRead, usePageRead, type BoxRead } from "./box-read";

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
  state: InstalledState;
  refresh: () => void;
  remove: (release: string) => Promise<boolean>;
}

const SETTLING_POLL_MS = 4_000;

function fromResponse(reply: AppsResponse): InstalledState {
  return reply.available
    ? { kind: "ready", apps: reply.apps }
    : { kind: "unavailable" };
}

/** The box's own apps, or on an edge's page those of the box behind `via`. */
export const appsRead = (via: string | null = null): BoxRead<InstalledState> => pageRead<InstalledState>(`apps ${via ?? ""}`, {
  ask: async () => fromResponse(await through(via, () => getApps())),
  refused: failed,
  next: (state) =>
    state.kind === "ready" && state.apps.some((app) => app.phase === "installing" || app.phase === "removing")
      ? SETTLING_POLL_MS
      : null,
});

export function useInstalledApps(): InstalledApps {
  const via = React.useContext(BoxVia);
  const { state, refresh } = usePageRead(appsRead(via));

  const remove = React.useCallback(
    async (release: string) => {
      try {
        await through(via, () => postAppRemove(release));
        refresh();
        return true;
      } catch (error) {
        if (!isUnauthorized(error) && !isAbort(error)) {
          const said = error instanceof Error ? error.message : "";
          toast.error(t("install.removeFailedTitle"), said.length > 0 ? said : t("install.failedFallback"), {
            help: "apps",
          });
        }
        return false;
      }
    },
    [refresh, via],
  );

  return { state, refresh, remove };
}
