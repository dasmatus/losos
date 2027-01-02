import * as React from "react";
import { Spinner } from "@/components/ui/progress";
import { TooltipProvider } from "@/components/ui/tooltip";
import { HelpLink } from "@/components/ui/help-link";
import { Rich, useT } from "@/lib/i18n-react";
import { loadMe, postEdgeCluster, postEdgePath, useMe, type EdgeDiscoveryState, type EdgePath, type EdgeProxy, type EdgeResponse } from "@/lib/api";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { heldWhy } from "./held-link";
import { LocalShareGroup } from "./local-share";
import { isStockName } from "./mesh-names";
import { TogetherSections } from "./mesh-together";
import { SpareTime } from "./spare-time";
import { Group, GroupCaption, PaneSection, Row, RowText, RowValue, StackRow, SwitchRow } from "./rows";
import { fmt } from "@/widgets/format";
import { useEdge, type EdgeView } from "./use-edge";
import type { SettingsForm } from "./use-settings-form";
import { JoinedGateway } from "./joined-gateway";
import { GatewayDetail } from "./gateway-detail";
import { GatewayRow } from "./gateway-row";
import { NeedsNameRow } from "./needs-name-row";
import { TlsRow } from "./tls-row";
import { joinable, tierWord, type Standing } from "./edge-link";

/* Joining the mesh, and the hours this box lends while nobody is using it.
 *
 * The one thing this pane must not get wrong is whose clock the hours are on.
 * They are the OWNER's. The taint that closes the window can only be written
 * by the edge — NodeRestriction lets nobody else — so the comparison happens
 * on a machine that is not this one, and for a while it happened against the
 * edge's own clock: a 23:00→07:00 window entered in Berlin was enforced
 * 00:00→08:00 in winter and 01:00→09:00 in summer, sliding an hour at each
 * DST change, which handed strangers the first hours of the owner's working
 * day — the exact thing the feature exists to prevent. The zone now travels
 * with the two bounds and the edge evaluates each box in its own.
 *
 * So the copy says "your local time", the strip is drawn in local hours with
 * no conversion anywhere, and the caption says the hours travel with the
 * setting. That sentence is load-bearing, not reassurance.
 *
 * Above all of it sits the edge gateway. The mesh is other boxes behind an
 * edge, and lososd looks for one every few seconds on the LAN by DNS-SD
 * (and at an opt-in registrar only when the owner set one) and refuses to
 * turn joining on when none answers. The first group shows that reading —
 * an animated search while a browse is running or none has answered, the
 * found gateway once there is one — and the Join switch is greyed with the
 * same reason while nothing is in reach — a switch the box is going to
 * refuse should not look like it will take. A box already joined keeps
 * its switch live, so the owner can still leave while the edge is away.
 */

/* The first group: the edge gateways this box can see, like Wi-Fi.
 *
 * The connected gateway sits at the top with a checkmark. Below it,
 * "Available on this network" lists every other gateway found over mDNS,
 * each with a signal (from the last /health), its tier, and whether it
 * proved trusted. Connect is on the row while the box has not joined that
 * gateway, and opens the dialog that says what joining changes. An info
 * button opens the same dialog: address, version, latency. A spinner next
 * to the section title is the browse
 * still running. The list follows GET /api/edge/watch, so a gateway
 * appearing or vanishing does not need a reload.
 *
 * One row per edge, because a box may have several in reach at once (its
 * own network's and the public one, say): sharing is allowed while ANY of
 * them answers, and trading only through one that passed the edge gateway
 * checks (its TPM showed a published LosOS image, its owner's signed
 * passport and LosOS's fee addresses). That sits next to each name as a
 * sign with a tooltip: a check for a trusted gateway, a warning for any
 * other, a stop sign for one this box caught tampered and stopped using.
 * The sign is a button so the same words are its accessible name — Base UI
 * shows no tooltip on touch, and a settings row must not hide half its
 * meaning in a hover. */

function LinkRow({
  path,
  cluster,
  held,
  leftBanned,
}: {
  path: EdgePath;
  cluster: string | null;
  held: string | null;
  leftBanned: string | null;
}) {
  const t = useT();
  const tier = path.tier ?? "secondary";
  const title =
    tier === "secondary"
      ? t("panes.mesh.link.secondary", { gateway: path.member ?? path.name })
      : t("panes.mesh.link.tertiary", { name: path.name });
  const detail =
    tier === "secondary"
      ? path.cluster != null
        ? t("panes.mesh.link.secondaryDetail", { cluster: path.cluster })
        : t("panes.mesh.link.secondaryLone")
      : cluster !== null
        ? t("panes.mesh.link.tertiaryFallback", { cluster })
        : t("panes.mesh.link.tertiaryDetail");
  /* A live custom domain holds the box to this edge, and a ban is the one
   * thing that moves it anyway (backend/src/edge.rs, choose_path). */
  const notes = [
    detail,
    held !== null ? t("panes.mesh.link.held") : null,
    leftBanned !== null ? t("panes.mesh.link.leftBanned", { url: leftBanned }) : null,
  ].filter((n): n is string => n !== null);
  return (
    <Row data-link-tier={tier} data-link-held={held !== null ? "yes" : "no"}>
      <RowText title={title} hint={notes.join(" ")} />
      <RowValue className={tier === "secondary" ? "text-ok" : undefined}>{tierWord(t, tier)}</RowValue>
    </Row>
  );
}

/* The box turns sharing off by itself after a long stretch with no edge and
 * back on a minute after one answers (backend/edge-core/src/pause.rs).
 * While it is paused this row says so above the edges, in both states. */
function PausedRow({ at, reachable }: { at: number; reachable: boolean }) {
  const t = useT();
  return (
    <Row data-sharing="paused">
      <RowText
        title={t("panes.mesh.edge.paused", { date: fmt.date(at * 1000), time: fmt.time(at * 1000) })}
        hint={t("panes.mesh.edge.pausedDetail")}
      />
      <RowValue className={reachable ? "text-ok" : "text-warn"}>
        {t(reachable ? "panes.mesh.edge.resuming" : "panes.mesh.edge.waiting")}
      </RowValue>
    </Row>
  );
}

function discoveryOf(edge: EdgeResponse): EdgeDiscoveryState {
  if (edge.edgeless) return "none";
  if (edge.discovery?.state !== undefined) return edge.discovery.state;
  if (edge.reachable) return "found";
  if (edge.checkedAt === null) return "searching";
  return "none";
}

function lastLookedAt(edge: EdgeResponse): number | null {
  return edge.discovery?.lastLookedAt ?? edge.checkedAt;
}

export function EdgeGroup({ view }: { view: EdgeView }) {
  const t = useT();
  const me = useMe();
  const admin = me === null || me.admin;
  const [picked, setPicked] = React.useState<EdgeProxy | null>(null);
  const [busy, setBusy] = React.useState(false);
  const { state } = view;
  const pausedAt = state.kind === "known" ? (state.edge.sharingPausedAt ?? null) : null;
  if (state.kind === "known" && state.edge.reachable) {
    const edges = state.edge.edges;
    const path = state.edge.path ?? null;
    const preferred = state.edge.preferredUrl ?? null;
    const connectedUrl = path?.url ?? null;
    const connected = connectedUrl !== null ? (edges.find((e) => e.url === connectedUrl) ?? null) : null;
    const available = edges.filter((e) => e.url !== connectedUrl);
    const looking = discoveryOf(state.edge) === "searching";
    const managedBy = state.edge.manage?.managedBy ?? null;
    const joining = state.edge.manage?.joining?.url ?? null;
    const standingOf = (edge: EdgeProxy): Standing => ({
      inUse: edge.url === connectedUrl,
      joined: edge.url === managedBy,
      joining: edge.url === joining,
      admin: admin === true,
    });
    const connect = async (edge: EdgeProxy): Promise<void> => {
      const name = edge.member ?? edge.name;
      const joins = joinable(edge, standingOf(edge));
      setBusy(true);
      try {
        await postEdgePath(edge.url);
        await loadMe();
        toast.done(t(joins ? "managed.joining.asked" : "panes.mesh.edge.connectedToast", { name }));
        setPicked(null);
        view.refresh();
      } catch (error) {
        const message = error instanceof Error ? error.message : "";
        toast.error(t("panes.mesh.edge.connectFailed"), message, { help: "edge-not-found" });
      } finally {
        setBusy(false);
      }
    };
    const forget = async (name: string): Promise<void> => {
      setBusy(true);
      try {
        await postEdgePath(null);
        await loadMe();
        toast.done(t("managed.joined.left", { name }));
        setPicked(null);
        view.refresh();
      } catch (error) {
        const message = error instanceof Error ? error.message : "";
        toast.error(t("managed.joined.leaveFailed"), message, { help: "edge-not-found" });
      } finally {
        setBusy(false);
      }
    };
    return (
      <PaneSection
        title={t("panes.mesh.edge.listTitle")}
        badge={looking ? <Spinner size={14} label={t("panes.mesh.edge.looking")} className="inline-block align-middle" /> : undefined}
      >
        <TooltipProvider>
          <Group data-edge-list="found">
            {pausedAt !== null && <PausedRow at={pausedAt} reachable />}
            {path !== null ? <LinkRow
                path={path}
                cluster={state.edge.cluster ?? null}
                held={state.edge.held ?? null}
                leftBanned={state.edge.leftBanned ?? null}
              /> : null}
            {path !== null && state.edge.publicTls != null ? (
              <TlsRow tls={state.edge.publicTls} />
            ) : null}
            {connected !== null ? (
              <GatewayRow
                edge={connected}
                standing={standingOf(connected)}
                last={available.length === 0}
                onInfo={() => setPicked(connected)}
              />
            ) : null}
            <div
              className="flex items-center gap-2 px-3.5 pt-2 pb-1 text-[12.5px] font-medium text-ink"
              data-edge-section="available"
            >
              {looking ? <Spinner size={12} label={t("panes.mesh.edge.looking")} /> : null}
              {t("panes.mesh.edge.available")}
            </div>
            {available.length === 0 ? (
              <Row last data-edge-empty="available">
                <RowText title={t("panes.mesh.edge.emptyAvailable")} />
              </Row>
            ) : (
              available.map((edge, i) => (
                <GatewayRow
                  key={edge.url}
                  edge={edge}
                  standing={standingOf(edge)}
                  last={i === available.length - 1}
                  onInfo={() => setPicked(edge)}
                />
              ))
            )}
          </Group>
        </TooltipProvider>
        <GroupCaption>
          {t(state.edge.official ? "panes.mesh.edge.caption" : "panes.mesh.edge.captionCompany")}
        </GroupCaption>
        {picked !== null ? (
          <GatewayDetail
            edge={picked}
            standing={standingOf(picked)}
            preferred={preferred === picked.url}
            busy={busy}
            onClose={() => setPicked(null)}
            onConnect={() => void connect(picked)}
            onForget={() => void forget(picked.member ?? picked.name)}
          />
        ) : null}
      </PaneSection>
    );
  }
  let title: string;
  let detail: React.ReactNode;
  let value: React.ReactNode = null;
  let tone: string | undefined;
  let mark: string = state.kind === "known" ? "none" : state.kind;
  let discovery: EdgeDiscoveryState | undefined;
  let caption: "panes.mesh.edge.caption" | "panes.mesh.edge.edgelessCaption" =
    "panes.mesh.edge.caption";
  if (state.kind === "failed") {
    title = t("panes.mesh.edge.unknown");
    detail = state.message;
  } else if (state.edge.edgeless) {
    /* Built with no edge (losos.edgeless): it is not looking, so "no edge
     * proxy found" would be a lie. The same sentence the daemon's 409 uses. */
    title = t("panes.mesh.edge.edgeless");
    detail = (
      <>
        {t("panes.mesh.edge.edgelessDetail")} <HelpLink entry="edgeless" />
      </>
    );
    value = t("panes.mesh.edge.edgelessValue");
    mark = "edgeless";
    discovery = "none";
    caption = "panes.mesh.edge.edgelessCaption";
  } else {
    const kind = discoveryOf(state.edge);
    discovery = kind;
    const looked = lastLookedAt(state.edge);
    const tried = state.edge.configuredUrl;
    const why = state.edge.lanSearched
      ? tried === null
        ? t("panes.mesh.edge.noneDetail")
        : t("panes.mesh.edge.noneTried", { url: tried })
      : t("panes.mesh.edge.lanUnsearched");
    const last =
      looked !== null ? t("panes.mesh.edge.lastLooked", { time: fmt.time(looked * 1000) }) : null;
    title = t("panes.mesh.edge.looking");
    /* Searching while a browse is running or none has answered yet: the
     * spinner is the reading, last looked is the time, and the handbook
     * page is the refusal the switches below are about to give. */
    detail = (
      <>
        {last !== null ? `${last}. ${why}` : t("panes.mesh.edge.searchingDetail")}{" "}
        <HelpLink entry="edge-not-found" />
      </>
    );
    value = <Spinner size={16} label={t("panes.mesh.edge.looking")} />;
    mark = "searching";
  }
  return (
    <PaneSection title={t("panes.mesh.edge.title")}>
      <Group>
        {pausedAt !== null && <PausedRow at={pausedAt} reachable={false} />}
        <Row last data-edge={mark} data-discovery={discovery}>
          <RowText title={title} detail={detail} />
          <RowValue className={tone}>{value}</RowValue>
        </Row>
      </Group>
      <GroupCaption>{t(caption)}</GroupCaption>
    </PaneSection>
  );
}

/* The secondary clusters in reach. A box belongs to one: the one its owner
 * put it in here, or the one it settled in first (the one with the most
 * gateways). It stays there while none of that cluster's gateways answers,
 * going tertiary meanwhile, because a box never moves its own membership:
 * only this button does. Taking effect at once, like the manage switch. */
export function ClusterGroup({ view, locked }: { view: EdgeView; locked: boolean }) {
  const t = useT();
  const me = useMe();
  const [busy, setBusy] = React.useState<string | null>(null);
  const { state } = view;
  if (state.kind !== "known" || state.edge.clusters == null) return null;
  const mine = state.edge.cluster ?? null;
  const rows = [...state.edge.clusters];
  if (mine !== null && !rows.some((c) => c.name === mine)) rows.push({ name: mine, gateways: [] });
  if (rows.length === 0) return null;
  const admin = me === null || me.admin;
  const held = (state.edge.held ?? null) !== null;
  const move = async (name: string): Promise<void> => {
    setBusy(name);
    try {
      await postEdgeCluster(name);
      toast.done(t("panes.mesh.cluster.moved", { cluster: name }));
    } catch (error) {
      const message = error instanceof Error ? error.message : "";
      toast.error(t("panes.mesh.cluster.failed"), message, { help: "edge-tiers" });
    } finally {
      setBusy(null);
      view.refresh();
    }
  };
  return (
    <PaneSection title={t("panes.mesh.cluster.title")}>
      <Group>
        {rows.map((c, i) => {
          const isMine = c.name === mine;
          return (
            <Row key={c.name} last={i === rows.length - 1} data-cluster={c.name} data-cluster-mine={isMine ? "yes" : "no"}>
              <RowText
                title={c.name}
                detail={
                  c.gateways.length === 0
                    ? t("panes.mesh.cluster.noneAnswers")
                    : t("panes.mesh.cluster.gateways", { gateways: c.gateways.join(", ") })
                }
              />
              {isMine ? (
                <RowValue className={c.gateways.length === 0 ? "text-warn" : "text-ok"}>
                  {t("panes.mesh.cluster.mine")}
                </RowValue>
              ) : admin ? (
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={locked || held || busy !== null}
                  onClick={() => void move(c.name)}
                >
                  {busy === c.name ? <Spinner size={14} /> : null}
                  {t("panes.mesh.cluster.move")}
                </Button>
              ) : null}
            </Row>
          );
        })}
      </Group>
      <GroupCaption>
        {t(held ? "panes.mesh.cluster.captionHeld" : "panes.mesh.cluster.caption")} <HelpLink entry="edge-tiers" />
      </GroupCaption>
    </PaneSection>
  );
}

export function MeshPane({ form }: { form: SettingsForm }) {
  const t = useT();
  const edge = useEdge();
  const edgeless = edge.edge?.edgeless === true;
  const joinId = React.useId();

  const draft = form.draft;
  const joined = draft?.clusterEnable ?? false;

  const disabled = form.locked || !form.ready || form.fixed;
  /* modules/cluster.nix asserts a name of the box's own before it may join,
   * read off the draft so renaming the box in Network frees the switch for
   * the same apply. lososd refuses the same apply (`MeshName::check`). Only
   * turning on is held back: a box already joined can leave. The Swarm join
   * itself needs no edge, whether the tunnel is on or not. */
  const needs =
    joined || (form.saved?.clusterEnable ?? false)
      ? null
      : isStockName(draft?.hostName ?? "")
        ? t("panes.mesh.needsName")
        : null;
  const joinDisabled = disabled || needs !== null;

  return (
    <>
      <EdgeGroup view={edge} />
      {!edgeless && <ClusterGroup view={edge} locked={form.locked} />}
      <LocalShareGroup view={edge} form={form} />
      {!edgeless && <JoinedGateway view={edge} />}
      <TogetherSections locked={form.locked} saved={form.saved} />

      <PaneSection title={t("panes.mesh.otherBoxes")}>
        <Group>
          {needs !== null && form.ready && <NeedsNameRow why={needs} />}
          <SwitchRow
            id={joinId}
            option="cluster.enable"
            title={t("panes.mesh.join")}
            why={heldWhy(form.fixed, "cluster.enable", form.locked ? undefined : needs)}
            checked={joined}
            disabled={joinDisabled}
            onCheckedChange={(next) => form.set("clusterEnable", next)}
            last
          />
        </Group>
        <GroupCaption>{t("panes.mesh.joinCaption")}</GroupCaption>
      </PaneSection>

      <SpareTime form={form} />
    </>
  );
}
