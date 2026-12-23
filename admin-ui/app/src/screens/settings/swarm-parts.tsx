import * as React from "react";

import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { copyText } from "@/screens/wizard/copy";
import { Row, RowText, RowValue } from "./rows";
import type { SwarmNode, SwarmStatus } from "./swarm-api";

/* Rows and fallbacks shared by the Docker Swarm section: the unavailable
 * status, the error sentence, a copyable token row and one Swarm node. */

export function swarmDown(): SwarmStatus {
  return {
    available: false,
    state: "unavailable",
    cluster: null,
    advertiseAddr: null,
    managers: [],
    workerToken: null,
    managerToken: null,
    nodes: [],
  };
}

export function said(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function TokenRow({
  label,
  value,
  action,
}: {
  label: string;
  value: string;
  action: MessageKey;
}) {
  const t = useT();
  const ref = React.useRef<HTMLElement>(null);
  const copy = async () => {
    if (await copyText(value, ref.current)) toast.done(t("swarm.copied"));
    else toast.error(t("swarm.copyFailed"), undefined, { help: "index" });
  };
  return (
    <Row data-testid="swarm-token">
      <RowText title={label} />
      <div className="flex min-w-0 items-center gap-2">
        <code ref={ref} className="min-w-0 truncate font-mono text-[12.5px] text-muted" title={value}>
          {value}
        </code>
        <Button size="sm" variant="secondary" onClick={() => void copy()}>
          {t(action)}
        </Button>
      </div>
    </Row>
  );
}

export function NodeRow({ node, last }: { node: SwarmNode; last: boolean }) {
  const t = useT();
  const detail = [
    `${t("swarm.node.role")}: ${node.role}`,
    `${t("swarm.node.status")}: ${node.status}`,
    `${t("swarm.node.addr")}: ${node.addr}`,
  ].join(" · ");
  return (
    <Row last={last} data-testid="swarm-node">
      <RowText title={node.hostname} detail={detail} />
      <RowValue>
        {t("swarm.node.availability")}: {node.availability}
      </RowValue>
    </Row>
  );
}
