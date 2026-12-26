import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";
import { Row, RowText, RowValue } from "./rows";
import type { SwarmStatus } from "./swarm-api";
import { NodeRow, TokenRow } from "./swarm-parts";

/* The rows inside the Docker Swarm group: one shape per Swarm state,
 * with the actions an administrator may take and the tokens a manager
 * shows. */

function ClusterRows({ view, last }: { view: SwarmStatus; last?: boolean }) {
  const t = useT();
  return (
    <>
      <Row data-testid="swarm-cluster">
        <RowText title={t("swarm.cluster")} />
        <RowValue className="truncate font-mono">{view.cluster ?? "—"}</RowValue>
      </Row>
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

function LeaveButton({ busy, canAct, onLeave }: { busy: string | null; canAct: boolean; onLeave: () => void }) {
  const t = useT();
  return (
    <Button size="sm" variant="destructive" disabled={!canAct} onClick={onLeave}>
      {busy === "leave" ? <Spinner size={14} /> : null}
      {t("swarm.action.leave")}
    </Button>
  );
}

export function SwarmStates({
  view,
  admin,
  canAct,
  busy,
  onStart,
  onJoin,
  onLeave,
}: {
  view: SwarmStatus | null;
  admin: boolean;
  canAct: boolean;
  busy: string | null;
  onStart: () => void;
  onJoin: () => void;
  onLeave: () => void;
}) {
  const t = useT();
  if (view === null) {
    return (
      <Row last>
        <RowText title={t("swarm.reading")} />
        <Spinner size={16} label={t("swarm.reading")} />
      </Row>
    );
  }
  const state = view.state;
  const unavailable = !view.available || state === "unavailable";
  if (unavailable) {
    return (
      <Row last data-testid="swarm-status" data-state="unavailable">
        <RowText title={t("swarm.state.unavailable")} detail={t("swarm.unavailable")} />
      </Row>
    );
  }
  if (state === "alone") {
    return (
      <>
        <Row data-testid="swarm-status" data-state="alone">
          <RowText title={t("swarm.state.alone")} />
          {admin ? (
            <div className="flex shrink-0 items-center gap-2">
              <Button size="sm" disabled={!canAct} onClick={onStart}>
                {busy === "start" ? <Spinner size={14} /> : null}
                {t("swarm.action.start")}
              </Button>
              <Button size="sm" variant="secondary" disabled={!canAct} onClick={onJoin}>
                {t("swarm.action.join")}
              </Button>
            </div>
          ) : null}
        </Row>
        <ClusterRows view={view} last />
      </>
    );
  }
  if (state === "manager") {
    return (
      <>
        <Row data-testid="swarm-status" data-state="manager">
          <RowText title={t("swarm.state.manager")} />
          {admin ? <LeaveButton busy={busy} canAct={canAct} onLeave={onLeave} /> : null}
        </Row>
        <ClusterRows view={view} />
        {admin && view.workerToken ? (
          <TokenRow label={t("swarm.workerToken")} value={view.workerToken} action="swarm.action.copyWorker" />
        ) : null}
        {admin && view.managerToken ? (
          <TokenRow label={t("swarm.managerToken")} value={view.managerToken} action="swarm.action.copyManager" />
        ) : null}
        {view.nodes.length === 0 ? (
          <Row last>
            <RowText title={t("swarm.nodes.empty")} />
          </Row>
        ) : (
          view.nodes.map((node, i) => (
            <NodeRow key={node.id} node={node} last={i === view.nodes.length - 1} />
          ))
        )}
      </>
    );
  }
  if (state === "worker") {
    return (
      <>
        <Row data-testid="swarm-status" data-state="worker">
          <RowText title={t("swarm.state.worker")} />
          {admin ? <LeaveButton busy={busy} canAct={canAct} onLeave={onLeave} /> : null}
        </Row>
        <ClusterRows view={view} last />
      </>
    );
  }
  if (state === "locked") {
    return (
      <Row last data-testid="swarm-status" data-state="locked">
        <RowText title={t("swarm.state.locked")} hint={t("swarm.locked")} />
        {admin ? <LeaveButton busy={busy} canAct={canAct} onLeave={onLeave} /> : null}
      </Row>
    );
  }
  return (
    <Row last data-testid="swarm-status" data-state="other">
      <RowText title={t("swarm.state.other", { state })} />
    </Row>
  );
}
