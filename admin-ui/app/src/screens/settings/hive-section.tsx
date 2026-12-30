import * as React from "react";

import { Badge } from "@/components/ui/badge";
import { isAbort } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { getHive, type HivePeer, type HiveView } from "./hive-api";
import { HivePairing } from "./hive-pairing";
import { Group, GroupCaption, PaneSection, Row, RowText, RowValue } from "./rows";

/* Settings › Mesh › Hive: the boxes this one is paired with in hivemind
 * (modules/hivemind.nix, handbook in-depth/hivemind). A paired box that
 * shares its storage may serve this box's people while it is busy; the edge
 * picks it, and the row says so while it does. Below the list, pairing:
 * show a code here or type the other box's. The list is read again every
 * half minute, since the edge moves people without asking the page. */

enum Pace {
  Recheck = 30_000,
}

function PeerRow({ peer, last }: { peer: HivePeer; last: boolean }) {
  const t = useT();
  return (
    <Row last={last} data-testid="hive-peer">
      <RowText title={peer.name} hint={t("hive.peer.key", { key: peer.key.slice(0, 16) })} />
      <div className="flex min-w-0 flex-col items-end gap-1 sm:flex-row sm:items-center sm:gap-2">
        {peer.moved && <Badge variant="warn">{t("hive.peer.moved")}</Badge>}
        <RowValue className="truncate font-mono text-[12.5px]" title={peer.url}>
          {peer.url}
        </RowValue>
      </div>
    </Row>
  );
}

function Peers({ view }: { view: HiveView | null }) {
  const t = useT();
  if (view === null) {
    return (
      <Row last>
        <RowText title={t("hive.reading")} />
      </Row>
    );
  }
  if (!view.on) {
    return (
      <Row last>
        <RowText title={t("hive.off")} hint={t("hive.offHint")} />
      </Row>
    );
  }
  const standby = (
    <Row last={view.peers.length === 0}>
      <RowText title={t("hive.thisBox")} hint={t(view.standby ? "hive.standbyHint" : "hive.notStandbyHint")} />
      <Badge variant={view.standby ? "ok" : "neutral"} data-testid="hive-standby">
        {t(view.standby ? "hive.standby" : "hive.notStandby")}
      </Badge>
    </Row>
  );
  return (
    <>
      {standby}
      {view.peers.length === 0 ? (
        <Row last>
          <RowText title={t("hive.none")} />
        </Row>
      ) : (
        view.peers.map((peer, i) => <PeerRow key={peer.key} peer={peer} last={i === view.peers.length - 1} />)
      )}
    </>
  );
}

export function HiveSection({ locked }: { locked: boolean }) {
  const t = useT();
  const [view, setView] = React.useState<HiveView | null>(null);
  const [round, setRound] = React.useState(0);

  React.useEffect(() => {
    if (locked) return;
    const ctl = new AbortController();
    const ask = () => {
      getHive(ctl.signal)
        .then(setView)
        .catch((e: unknown) => {
          // A box without the plugin has no hive to show.
          if (!isAbort(e)) setView({ on: false, standby: false, key: null, peers: [] });
        });
    };
    ask();
    const timer = window.setInterval(ask, Pace.Recheck);
    return () => {
      ctl.abort();
      window.clearInterval(timer);
    };
  }, [locked, round]);

  return (
    <PaneSection data-testid="mesh-hive" title={t("hive.title")} hint={t("hive.caption")}>
      <Group>
        <Peers view={view} />
      </Group>
      {view?.on === true && <HivePairing locked={locked} onPaired={() => setRound((r) => r + 1)} />}
      <GroupCaption>{t("hive.caption")}</GroupCaption>
    </PaneSection>
  );
}
