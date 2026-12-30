import { useT } from "@/lib/i18n-react";
import { Row, RowText, RowValue } from "./rows";
import type { SwarmNode, SwarmStatus } from "./swarm-api";

/* What the Docker Swarm section shares: the status of a daemon that does
 * not answer, and the row of one node. */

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

export function said(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
