import { Button } from "@/components/ui/button";
import type { EdgeProxy } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { connectable, tierWord, type Standing } from "./edge-link";
import { EdgeSign, trustedWord } from "./edge-sign";
import { Row, RowText, RowValue } from "./rows";
import { Check, Info } from "@keyline-icons/react";

/* One edge gateway in the Mesh page's list: its signal or a checkmark, its
 * address, and Connect while the box has not joined it. */

function signalBars(ms: number | undefined): number {
  if (ms === undefined) return 0;
  if (ms < 20) return 4;
  if (ms < 50) return 3;
  if (ms < 150) return 2;
  return 1;
}

function Signal({ ms }: { ms: number | null | undefined }) {
  const n = signalBars(ms ?? undefined);
  const bars = ["h-1", "h-1.5", "h-2.5", "h-3.5"] as const;
  return (
    <span data-signal={String(n)} className="inline-flex h-3.5 items-end gap-px" aria-hidden>
      {bars.map((h, i) => (
        <span key={h} className={cn("w-0.5 rounded-sm", h, i < n ? "bg-ink" : "bg-hair")} />
      ))}
    </span>
  );
}

function edgeDetail(t: ReturnType<typeof useT>, edge: EdgeProxy): string {
  const via = t(edge.source === "configured" ? "panes.mesh.edge.viaInternet" : "panes.mesh.edge.viaLan");
  const cluster = edge.cluster ?? edge.officialCluster;
  return cluster != null
    ? t("panes.mesh.edge.inCluster", { via, cluster, url: edge.url })
    : t("panes.mesh.edge.where", { via, url: edge.url });
}

export function GatewayRow({
  edge,
  standing,
  last,
  onInfo,
}: {
  edge: EdgeProxy;
  standing: Standing;
  last: boolean;
  /** Opens the gateway's dialog, which says what connecting does. */
  onInfo: () => void;
}) {
  const t = useT();
  const { inUse } = standing;
  const detail = edgeDetail(t, edge);
  const name = edge.member ?? edge.name;
  return (
    <Row
      last={last}
      data-edge="found"
      data-edge-official={edge.official ? "yes" : "no"}
      data-edge-gateway={edge.gateway?.state ?? "none"}
      data-edge-tier={edge.tier ?? "secondary"}
      data-edge-in-use={inUse ? "yes" : "no"}
      data-edge-url={edge.url}
    >
      <RowText
        title={
          <span className="inline-flex items-center gap-1.5">
            {inUse ? (
              <KeylineIcon icon={Check} size={16} strokeWidth={2} className="text-ok" />
            ) : (
              <Signal ms={edge.latencyMs} />
            )}
            <span>{name}</span>
            <EdgeSign edge={edge} />
          </span>
        }
        detail={
          edge.gateway?.state === "trusted"
            ? t("panes.mesh.edge.ownedBy", { url: detail, owner: edge.gateway.owner })
            : `${detail} · ${trustedWord(t, edge)}`
        }
      />
      <div className="flex shrink-0 items-center gap-2">
        {edge.gateway?.state === "disabled" ? (
          <RowValue className="text-danger">{t("panes.mesh.edge.disabled")}</RowValue>
        ) : (
          <RowValue className={inUse ? "text-ok" : undefined}>
            {inUse
              ? t("panes.mesh.edge.inUse", { tier: tierWord(t, edge.tier) })
              : tierWord(t, edge.tier)}
          </RowValue>
        )}
        {connectable(edge, standing) && (
          <Button type="button" size="sm" data-edge-connect={edge.url} onClick={onInfo}>
            {t("panes.mesh.edge.connect")}
          </Button>
        )}
        <Button
          type="button"
          variant="ghost"
          size="icon-xs"
          data-edge-info={edge.url}
          aria-label={t("panes.mesh.edge.info")}
          onClick={onInfo}
        >
          <KeylineIcon icon={Info} size={16} strokeWidth={2} />
        </Button>
      </div>
    </Row>
  );
}
