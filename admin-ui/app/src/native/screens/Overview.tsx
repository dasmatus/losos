/* Your box: whether it answers, a change being applied, and the disk.
 * The port of the companion's OverviewPane (health, status, storage). */

import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Note, Panel } from "../kit";
import { useRead } from "./useRead";
import { StorageBody } from "./Storage";

export function Overview({ url }: { url: string }) {
  const t = useT();
  const health = useRead(url, "/api/health");
  const status = useRead(url, "/api/status");
  const storage = useRead(url, "/api/storage");
  const ok = health.kind === "done" && health.data.ok === true;
  const word =
    health.kind === "loading"
      ? t("native.health.asking")
      : health.kind === "failed"
        ? t("native.health.failed", { reason: health.reason })
        : ok
          ? t("native.health.ok")
          : t("native.health.down");
  const state = status.kind === "done" ? status.data.state : undefined;
  const message = status.kind === "done" && typeof status.data.message === "string" ? status.data.message : "";
  return (
    <div className="flex flex-col gap-4">
      <Panel title={t("native.tab.overview")}>
        <div className="flex items-center gap-3">
          <span
            aria-hidden="true"
            className={cn(
              "size-2.5 rounded-full",
              health.kind === "loading" ? "bg-line" : health.kind === "failed" ? "bg-warn" : ok ? "bg-ok" : "bg-crit",
            )}
          />
          <div>
            <div className="font-medium">{word}</div>
            <div className="text-xs text-muted">{url}</div>
          </div>
        </div>
      </Panel>
      {(state === "building" || state === "failed") && (
        <Panel title={state === "building" ? t("native.status.building") : t("native.status.failed")}>
          {message !== "" && <Note>{message}</Note>}
        </Panel>
      )}
      <Panel title={t("native.tab.storage")}>
        {storage.kind === "done" ? <StorageBody d={storage.data} /> : storage.kind === "failed" ? <Note tone="bad">{storage.reason}</Note> : null}
      </Panel>
    </div>
  );
}

