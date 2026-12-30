import { Spinner } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";
import { Row, RowText, RowValue } from "./rows";
import type { SwarmStatus } from "./swarm-api";
import { NodeRow } from "./swarm-parts";

/* The rows inside the Docker Swarm group: one shape per Swarm state. */

function ClusterRows({ view, last }: { view: SwarmStatus; last: boolean }) {
  const t = useT();
  return (
    <>
      {view.cluster ? (
        <Row data-testid="swarm-cluster">
          <RowText title={t("swarm.cluster")} />
          <RowValue className="truncate font-mono">{view.cluster}</RowValue>
        </Row>
      ) : null}
      <Row data-testid="swarm-advertise">
        <RowText title={t("swarm.advertise")} />
        <RowValue className="truncate font-mono">{view.advertiseAddr ?? "—"}</RowValue>
      </Row>
      <Row last={last}>
        <RowText title={t("swarm.routingMesh")} />
        <RowValue className="font-mono">losos-mesh</RowValue>
      </Row>
    </>
  );
}

function ManagerRows({ view }: { view: SwarmStatus }) {
  const t = useT();
  return (
    <>
      <Row data-testid="swarm-status" data-state="manager">
        <RowText title={t("swarm.state.manager")} hint={t("swarm.managerHint")} />
      </Row>
      <ClusterRows view={view} last={false} />
      {view.nodes.length === 0 ? (
        <Row last>
          <RowText title={t("swarm.nodes.empty")} />
        </Row>
      ) : (
        view.nodes.map((node, i) => <NodeRow key={node.id} node={node} last={i === view.nodes.length - 1} />)
      )}
    </>
  );
}

export function SwarmStates({ view, runs }: { view: SwarmStatus | null; runs: boolean }) {
  const t = useT();
  if (view === null) {
    return (
      <Row last>
        <RowText title={t("swarm.reading")} />
        <Spinner size={16} label={t("swarm.reading")} />
      </Row>
    );
  }
  const state = view.available ? view.state : runs ? "unavailable" : "alone";
  switch (state) {
    case "unavailable":
      return (
        <Row last data-testid="swarm-status" data-state="unavailable">
          <RowText title={t("swarm.state.unavailable")} detail={t("swarm.unavailable")} />
        </Row>
      );
    case "alone":
      return (
        <Row last data-testid="swarm-status" data-state="alone">
          <RowText title={t("swarm.state.alone")} hint={t("swarm.aloneHint")} />
        </Row>
      );
    case "manager":
      return <ManagerRows view={view} />;
    case "worker":
      return (
        <>
          <Row data-testid="swarm-status" data-state="worker">
            <RowText title={t("swarm.state.worker")} hint={t("swarm.workerHint")} />
          </Row>
          <ClusterRows view={view} last />
        </>
      );
    case "locked":
      return (
        <Row last data-testid="swarm-status" data-state="locked">
          <RowText title={t("swarm.state.locked")} hint={t("swarm.locked")} />
        </Row>
      );
    default:
      return (
        <Row last data-testid="swarm-status" data-state="other">
          <RowText title={t("swarm.state.other", { state })} />
        </Row>
      );
  }
}
