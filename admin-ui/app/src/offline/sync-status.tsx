import * as React from "react";

import { Badge, StatusDot, type DotState } from "@/components/ui/badge";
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

export function OfflineSyncStatus({ compact = false }: { compact?: boolean }) {
  const t = useT();
  const reach = React.useSyncExternalStore(subscribeReach, getReach, () => "unknown" as const);
  const sync = React.useSyncExternalStore(subscribeSyncStatus, getSyncStatus, () => EMPTY);
  const phase = syncPhase(reach, sync);
  const count = phase === "conflict" ? sync.conflicts : sync.pending;
  const variant = phase === "conflict" ? "crit" : phase === "synced" || phase === "syncing" ? "ok" : "warn";
  const dot: DotState =
    phase === "conflict" ? "crit" : phase === "synced" ? "ok" : phase === "syncing" ? "pending" : "warn";
  const label = count > 0 ? t(LABEL[phase], { count }) : t(LABEL[phase]);
  const title = sync.conflictPaths.length > 0 ? sync.conflictPaths.join("\n") : undefined;
  if (compact) {
    return (
      <StatusDot
        state={dot}
        className="mx-auto"
        role="status"
        aria-live="polite"
        aria-hidden={false}
        aria-label={label}
        title={label}
        data-testid="offline-sync-status"
        data-phase={phase}
      />
    );
  }
  return (
    <Badge
      variant={variant}
      role="status"
      aria-live="polite"
      data-testid="offline-sync-status"
      data-phase={phase}
      title={title}
      className="self-start justify-start px-2"
    >
      <StatusDot state={dot} />
      {label}
    </Badge>
  );
}
