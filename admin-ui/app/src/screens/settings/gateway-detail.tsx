import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import type { EdgeProxy } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { connectable, joinable, tierWord, type Standing } from "./edge-link";
import { trustedWord } from "./edge-sign";

/** An edge gateway's address, version and latency, what connecting to it
 *  means, and the buttons that connect or leave. */
export function GatewayDetail({
  edge,
  standing,
  preferred,
  busy,
  onClose,
  onConnect,
  onForget,
}: {
  edge: EdgeProxy;
  standing: Standing;
  preferred: boolean;
  busy: boolean;
  onClose: () => void;
  onConnect: () => void;
  onForget: () => void;
}) {
  const t = useT();
  const titleId = React.useId();
  const { joined, joining, admin } = standing;
  const joins = joinable(edge, standing);
  return (
    <Dialog open onOpenChange={(open) => { if (!open) onClose(); }} labelledBy={titleId} data-edge-detail={edge.url}>
      <DialogHeader>
        <DialogTitle id={titleId}>{edge.member ?? edge.name}</DialogTitle>
        <DialogDescription>{t("panes.mesh.edge.info")}</DialogDescription>
      </DialogHeader>
      <DialogBody>
        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
          <dt className="text-ink">{t("panes.mesh.edge.address")}</dt>
          <dd className="min-w-0 break-all">{edge.url}</dd>
          <dt className="text-ink">{t("panes.mesh.edge.version")}</dt>
          <dd>{edge.version ?? t("panes.mesh.edge.versionUnknown")}</dd>
          <dt className="text-ink">{t("panes.mesh.edge.latency")}</dt>
          <dd>
            {edge.latencyMs != null
              ? t("panes.mesh.edge.latencyMs", { ms: edge.latencyMs })
              : t("panes.mesh.edge.versionUnknown")}
          </dd>
          <dt className="text-ink">{tierWord(t, edge.tier)}</dt>
          <dd>{trustedWord(t, edge)}</dd>
          {joins ? <dt className="text-ink">{t("managed.connect.what")}</dt> : null}
          {joins ? <dd>{t("managed.connect.answer")}</dd> : null}
        </dl>
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="secondary" onClick={onClose}>
          {t("panes.mesh.edge.close")}
        </Button>
        {admin && (preferred || joined || joining) ? (
          <Button type="button" variant="destructive" disabled={busy} onClick={onForget}>
            {t("managed.joined.leave")}
          </Button>
        ) : null}
        {connectable(edge, standing) ? (
          <Button type="button" disabled={busy} onClick={onConnect}>
            {t("panes.mesh.edge.connect")}
          </Button>
        ) : null}
      </DialogFooter>
    </Dialog>
  );
}
