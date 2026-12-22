import * as React from "react";

import { StatusDot, type DotState } from "@/components/ui/badge";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { Alert as AlertIcon, CircleCheck } from "@keyline-icons/react";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { getSyncStatus, subscribeSyncStatus, type SyncStatus } from "./db";
import { getReach, subscribeReach } from "./reachability";

export type SyncPhase = "synced" | "offline" | "offlineWaiting" | "waiting" | "syncing" | "conflict";

const LABEL: Record<SyncPhase, MessageKey> = {
  synced: "offline.sync.synced",
  offline: "offline.sync.offline",
  offlineWaiting: "offline.sync.offlineWaiting",
  waiting: "offline.sync.waiting",
  syncing: "offline.sync.syncing",
  conflict: "offline.sync.conflict",
};

const EMPTY: SyncStatus = {
  pending: 0,
  syncing: false,
  conflicts: 0,
  conflictPaths: [],
  lastSyncedAt: null,
  lastError: null,
};

export function syncPhase(reach: string, sync: SyncStatus): SyncPhase {
  if (sync.syncing) return "syncing";
  if (sync.conflicts > 0) return "conflict";
  if (sync.pending > 0) return reach === "offline" ? "offlineWaiting" : "waiting";
  if (reach === "offline") return "offline";
  return "synced";
}

/* Whether this tab's document edits reached the box. Beside the person's
 * name it is one mark: a check when synced, a warning while edits wait or
 * clash. On the icon rail, where the name is hidden, it is a dot. */
export function OfflineSyncStatus({ rail = false }: { rail?: boolean }) {
  const t = useT();
  const reach = React.useSyncExternalStore(subscribeReach, getReach, () => "unknown" as const);
  const sync = React.useSyncExternalStore(subscribeSyncStatus, getSyncStatus, () => EMPTY);
  const phase = syncPhase(reach, sync);
  const count = phase === "conflict" ? sync.conflicts : sync.pending;
  const dot: DotState =
    phase === "conflict" ? "crit" : phase === "synced" ? "ok" : phase === "syncing" ? "pending" : "warn";
  const label = count > 0 ? t(LABEL[phase], { count }) : t(LABEL[phase]);
  const title = sync.conflictPaths.length > 0 ? `${label}\n${sync.conflictPaths.join("\n")}` : label;
  const shared = { role: "status", "aria-live": "polite", "aria-label": label, title, "data-testid": "offline-sync-status", "data-phase": phase } as const;
  if (rail) return <StatusDot state={dot} className="mx-auto" aria-hidden={false} {...shared} />;
  const icon = phase === "synced" ? CircleCheck : AlertIcon;
  const tone = phase === "synced" ? "text-ok" : phase === "conflict" ? "text-crit" : "text-warn";
  // One fixed box for every phase, so a phase change never moves the menu anchored to the row.
  return (
    <span className={cn("inline-flex size-[13px] shrink-0 items-center justify-center", tone)} {...shared}>
      {phase === "syncing" ? (
        <StatusDot state="pending" />
      ) : (
        <KeylineIcon icon={icon} size={13} strokeWidth={1.75} color="currentColor" aria-hidden="true" />
      )}
    </span>
  );
}
