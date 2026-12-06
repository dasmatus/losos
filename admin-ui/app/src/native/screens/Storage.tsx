/* Storage: the disk the box reports (the companion's StoragePane, read
 * side; the reserve spend follows with the other actions in stage 2). */

import { formatBytes } from "@/lib/apps";
import { useT } from "@/lib/i18n-react";
import { setCssVar } from "@/lib/utils";
import { Note, Panel } from "../kit";
import { num, useRead } from "./useRead";

export function StorageBody({ d }: { d: Record<string, unknown> }) {
  const t = useT();
  const used = num(d, "usedBytes");
  const total = num(d, "totalBytes");
  if (used === null || total === null || total <= 0) return <Note>{t("native.storage.none")}</Note>;
  const share = Math.min(1, Math.max(0, used / total));
  return (
    <div className="flex flex-col gap-2">
      <div className="h-2 w-full overflow-hidden rounded-full bg-sunk">
        <div
          ref={(el) => setCssVar(el, "--share", String(share))}
          className="h-full w-[calc(var(--share,0)*100%)] rounded-full bg-accent"
        />
      </div>
      <Note>{t("native.storage.used", { used: formatBytes(used), total: formatBytes(total) })}</Note>
    </div>
  );
}

export function Storage({ url }: { url: string }) {
  const t = useT();
  const storage = useRead(url, "/api/storage");
  return (
    <Panel title={t("native.tab.storage")}>
      {storage.kind === "done" ? (
        <StorageBody d={storage.data} />
      ) : storage.kind === "failed" ? (
        <Note tone="bad">{storage.reason}</Note>
      ) : null}
    </Panel>
  );
}
