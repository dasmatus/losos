import { getUserApps, type UserAppsResponse } from "@/lib/api";
import { pageRead, usePageRead } from "@/screens/settings/box-read";

/* The owner's own apps (GET /api/user-apps). The box holds the list. */

export type Listed = { state: "failed" } | { state: "ready"; list: UserAppsResponse };

export interface UserApps {
  listed: Listed;
  /** The box keeps no more apps than it has now. */
  full: boolean;
  reload: () => void;
}

export const userAppsRead = pageRead<Listed>("own apps", {
  ask: async () => {
    const list = await getUserApps();
    // An older lososd answers this route with nothing it knows.
    return Array.isArray(list.apps) ? { state: "ready", list } : { state: "failed" };
  },
  refused: () => ({ state: "failed" }),
});

export function useUserApps(): UserApps {
  const { state: listed, refresh } = usePageRead(userAppsRead);
  return { listed, full: listed.state === "ready" && listed.list.apps.length >= listed.list.limits.apps, reload: refresh };
}
