import { Badge } from "@/components/ui/badge";
import { useT } from "@/lib/i18n-react";
import { getHive, type HivePeer, type HivePooled, type HiveView } from "./hive-api";
import { partRead, usePartRead } from "./box-read";
import { HivePairing } from "./hive-pairing";
import { Group, GroupCaption, PaneSection, Row, RowText, RowValue } from "./rows";

/* Settings › Mesh › Hive: the boxes this one is paired with in hivemind
 * (modules/hivemind.nix, handbook in-depth/hivemind), then those the edge
 * gateway of this network listed (modules/docker/storage-pool.nix). A paired box that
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

/** A box that is here because the same edge gateway lists it. */
function PooledRow({ box, last }: { box: HivePooled; last: boolean }) {
  const t = useT();
  return (
    <Row last={last} data-testid="hive-pooled">
      <RowText title={box.name} hint={t("hive.pooledHint")} detail={t("hive.pooledDetail")} />
      <Badge>{t("hive.pooled")}</Badge>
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
    <Row>
      <RowText title={t("hive.thisBox")} hint={t(view.standby ? "hive.standbyHint" : "hive.notStandbyHint")} />
      <Badge variant={view.standby ? "ok" : "neutral"} data-testid="hive-standby">
        {t(view.standby ? "hive.standby" : "hive.notStandby")}
      </Badge>
    </Row>
  );
  return (
    <>
      {standby}
      {view.peers.length + view.pool.length === 0 ? (
        <Row last>
          <RowText title={t("hive.none")} />
        </Row>
      ) : (
        <>
          {view.peers.map((peer, i) => (
            <PeerRow key={peer.key} peer={peer} last={view.pool.length === 0 && i === view.peers.length - 1} />
          ))}
          {view.pool.map((box, i) => (
            <PooledRow key={box.key} box={box} last={i === view.pool.length - 1} />
          ))}
        </>
      )}
    </>
  );
}

export const hiveRead = partRead<HiveView>("hive", {
  ask: () => getHive(),
  // A box without the plugin has no hive to show.
  refused: () => ({ on: false, standby: false, key: null, peers: [], pool: [] }),
  next: () => Pace.Recheck,
});

export function HiveSection({ locked }: { locked: boolean }) {
  const t = useT();
  const { state: view, refresh } = usePartRead(hiveRead);

  return (
    <PaneSection data-testid="mesh-hive" title={t("hive.title")} hint={t("hive.caption")}>
      <Group>
        <Peers view={view} />
      </Group>
      {view?.on === true && <HivePairing locked={locked} onPaired={refresh} />}
      <GroupCaption>{t("hive.caption")}</GroupCaption>
    </PaneSection>
  );
}
