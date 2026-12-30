import * as React from "react";
import {
  ApiError,
  deleteBackupTarget,
  getBackup,
  isUnauthorized,
  postBackupRestore,
  postBackupRun,
  postBackupTarget,
  postBackupTargetBought,
  postErase,
  postEraseCancel,
  type BackupResponse,
  type BackupTargetInput,
} from "@/lib/api";
import { toast } from "@/components/ui/toast";
import { t } from "@/lib/i18n";
import type { MessageKey } from "@/lib/i18n";
import { failed, pageRead, usePageRead } from "./box-read";

/* Backups and the full erase, as lososd sees them (`GET /api/backup`).
 *
 * One view feeds both panes: the Backup pane shows the bucket, the last
 * backup and a restore; the Reset pane shows an erase under way and the
 * report the last one left. While a backup, a restore or an erase is going,
 * the view is asked for every two seconds, which is also lososd's own tick,
 * so the countdown and the phase move without a reload. Nothing going on
 * means one request.
 *
 * Once an erase reaches the restart the box goes away mid-poll. A failed
 * request then is the expected outcome, not an error, so the hook keeps
 * the last view and says the box is restarting. */

export const BACKUP_POLL_MS = 2000;

export type BackupState =
  | { kind: "failed"; message: string }
  /** `gone`: the box stopped answering after an erase reached its restart. */
  | { kind: "ready"; view: BackupResponse; at: number; gone: boolean };

export interface BackupData {
  state: BackupState;
  /** The box stopped answering after an erase reached its restart. */
  gone: boolean;
  busy: boolean;
  refresh: () => void;
  saveTarget: (target: BackupTargetInput) => Promise<boolean>;
  useBought: (order: string) => Promise<boolean>;
  forgetTarget: () => Promise<boolean>;
  backUp: () => Promise<boolean>;
  restore: (code: string) => Promise<boolean>;
  erase: (backup: boolean) => Promise<boolean>;
  cancelErase: () => Promise<boolean>;
}

/* Every field has a fallback, so a box that answers with less (an older
 * lososd, or one that does not serve the route at all) shows "no bucket"
 * rather than a broken pane. */
function viewOf(reply: Partial<BackupResponse>): BackupResponse {
  return {
    target: reply.target ?? null,
    last: reply.last ?? null,
    job: reply.job ?? null,
    erase: reply.erase ?? null,
    lastErase: reply.lastErase ?? null,
    graceSeconds: reply.graceSeconds ?? 900,
  };
}

function active(view: BackupResponse): boolean {
  return view.erase !== null || view.job?.state === "running";
}

function restarting(state: BackupState | undefined): boolean {
  const phase = state?.kind === "ready" ? state.view.erase?.phase : undefined;
  return phase === "restarting" || phase === "resetting";
}

export const backupRead = pageRead<BackupState>("backup", {
  ask: async () => ({ kind: "ready", view: viewOf(await getBackup()), at: Date.now(), gone: false }),
  refused: (error, last) => (last?.kind === "ready" && restarting(last) ? { ...last, gone: true } : failed(error)),
  next: (state) => (state.kind === "ready" && (state.gone || active(state.view)) ? BACKUP_POLL_MS : null),
});

export function useBackup(): BackupData {
  const { state, refresh } = usePageRead(backupRead);
  const [busy, setBusy] = React.useState(false);

  /* One request at a time. Every action is followed by a fresh read rather
   * than trusting its reply, because the reply of each is only a piece of
   * the view. A refusal is a toast with lososd's own sentence. */
  const act = React.useCallback(
    async (fn: () => Promise<unknown>, failedKey: MessageKey, done?: () => void) => {
      setBusy(true);
      try {
        await fn();
        done?.();
        return true;
      } catch (error) {
        if (!isUnauthorized(error)) {
          const said = error instanceof ApiError || error instanceof Error ? error.message : "";
          toast.error(t(failedKey), said, { help: "backup-and-erase" });
        }
        return false;
      } finally {
        setBusy(false);
        refresh();
      }
    },
    [refresh],
  );

  return {
    state,
    gone: state.kind === "ready" && state.gone,
    busy,
    refresh,
    saveTarget: (target) =>
      act(
        () => postBackupTarget(target),
        "panes.backup.toast.targetFailed",
        () => toast.done(t("panes.backup.toast.targetSaved")),
      ),
    useBought: (order) =>
      /* The target is kept either way; an edge that would not take the
       * key is said at once rather than at the first backup. */
      act(async () => {
        const { keyed } = await postBackupTargetBought(order);
        if (keyed) toast.done(t("panes.backup.toast.boughtSaved"));
        else
          toast.error(t("panes.backup.toast.notKeyed"), t("panes.backup.toast.notKeyedBody"), {
            help: "backup-and-erase",
          });
      }, "panes.backup.toast.targetFailed"),
    forgetTarget: () =>
      act(
        () => deleteBackupTarget(),
        "panes.backup.toast.targetFailed",
        () => toast.done(t("panes.backup.toast.targetForgotten")),
      ),
    backUp: () => act(() => postBackupRun(), "panes.backup.toast.backupFailed"),
    restore: (code) => act(() => postBackupRestore(code), "panes.backup.toast.restoreFailed"),
    erase: (backup) => act(() => postErase(backup), "panes.erase.toast.failed"),
    cancelErase: () =>
      act(
        () => postEraseCancel(),
        "panes.erase.toast.cancelFailed",
        () => toast.success(t("panes.erase.toast.cancelled"), t("panes.erase.toast.cancelledBody")),
      ),
  };
}

/** Seconds left on the countdown, counted down locally between polls. */
export function useSecondsLeft(state: BackupState): number | null {
  const [now, setNow] = React.useState(() => Date.now());
  const left =
    state.kind === "ready" && state.view.erase?.secondsLeft != null
      ? state.view.erase.secondsLeft
      : null;
  React.useEffect(() => {
    if (left === null) return;
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, [left]);
  if (left === null || state.kind !== "ready") return null;
  return Math.max(0, left - Math.floor((now - state.at) / 1000));
}
