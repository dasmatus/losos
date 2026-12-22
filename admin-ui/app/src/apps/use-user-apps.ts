import * as React from "react";
import { getUserApps, type UserAppsResponse } from "@/lib/api";

/* The owner's own apps (GET /api/user-apps). The box holds the list;
 * nothing here is cached in the browser. */

export type Listed = { state: "loading" } | { state: "failed" } | { state: "ready"; list: UserAppsResponse };

export interface UserApps {
  listed: Listed;
  /** The box keeps no more apps than it has now. */
  full: boolean;
  reload: () => void;
}

export function useUserApps(active: boolean): UserApps {
  const [listed, setListed] = React.useState<Listed>({ state: "loading" });
  const reload = React.useCallback(() => {
    getUserApps().then(
      // An older lososd answers this route with nothing it knows.
      (list) => setListed(Array.isArray(list.apps) ? { state: "ready", list } : { state: "failed" }),
      () => setListed({ state: "failed" }),
    );
  }, []);
  React.useEffect(() => {
    if (active) reload();
  }, [active, reload]);
  return { listed, full: listed.state === "ready" && listed.list.apps.length >= listed.list.limits.apps, reload };
}
