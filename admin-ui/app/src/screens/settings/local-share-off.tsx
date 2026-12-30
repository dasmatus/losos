import * as React from "react";

import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { useT } from "@/lib/i18n-react";
import { getMeshStorage, type StorageVolume } from "./mesh-storage-api";
import { Group, Row, RowText, RowValue } from "./rows";
import { getSwarm, type SwarmStatus } from "./swarm-api";

/* What turning off sharing with this network stops on this box, asked
 * before the switch moves: its place in the Docker Swarm, and each volume
 * with a copy here. Nothing is deleted (modules/docker/swarm-leave.sh), so
 * the dialog says what stops until sharing is on again. */

/** Whether the other boxes can go on writing to a volume without this one. */
function goesOn(volume: StorageVolume, box: string): boolean {
  const others = volume.current.filter((name) => name !== box).length;
  return others > volume.boxes.length / 2;
}

function SwarmRow({ swarm, last }: { swarm: SwarmStatus; last: boolean }) {
  const t = useT();
  const others = swarm.nodes.filter((node) => node.role === "manager" && node.status === "ready").length > 1;
  const alone = swarm.state === "manager" && !others;
  return (
    <Row last={last} data-testid="local-share-off-swarm" data-alone={alone}>
      <RowText title={t(alone ? "localShare.off.swarmAlone" : "localShare.off.swarmOthers")} />
    </Row>
  );
}

function VolumeRow({ volume, box, last }: { volume: StorageVolume; box: string; last: boolean }) {
  const t = useT();
  const fine = goesOn(volume, box);
  return (
    <Row last={last} data-testid="local-share-off-volume" data-goes-on={fine}>
      <RowText title={volume.name} />
      <RowValue className={fine ? undefined : "text-warn"}>
        {t(fine ? "localShare.off.volumeGoesOn" : "localShare.off.volumeWaits")}
      </RowValue>
    </Row>
  );
}

export function LocalShareOff({ onKeep, onOff }: { onKeep: () => void; onOff: () => void }) {
  const t = useT();
  const id = React.useId();
  const [swarm, setSwarm] = React.useState<SwarmStatus | null>(null);
  const [held, setHeld] = React.useState<{ box: string; volumes: StorageVolume[] }>({ box: "", volumes: [] });

  React.useEffect(() => {
    const ctl = new AbortController();
    // A box that cannot answer has nothing to add to the question.
    getSwarm(ctl.signal)
      .then(setSwarm)
      .catch(() => undefined);
    getMeshStorage(ctl.signal)
      .then((storage) => {
        if (!storage.on) return;
        const box = storage.thisBox;
        setHeld({ box, volumes: storage.volumes.filter((volume) => volume.boxes.includes(box)) });
      })
      .catch(() => undefined);
    return () => ctl.abort();
  }, []);

  const inSwarm = swarm !== null && (swarm.state === "manager" || swarm.state === "worker");
  const { box, volumes } = held;
  return (
    <Dialog open onOpenChange={onKeep} labelledBy={`${id}-title`} describedBy={`${id}-body`}>
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("localShare.off.title")}</DialogTitle>
        <DialogDescription id={`${id}-body`}>{t("localShare.off.body")}</DialogDescription>
      </DialogHeader>
      {(inSwarm || volumes.length > 0) && (
        <DialogBody>
          <Group>
            {inSwarm && <SwarmRow swarm={swarm} last={volumes.length === 0} />}
            {volumes.map((volume, i) => (
              <VolumeRow
                key={`${volume.account}/${volume.name}`}
                volume={volume}
                box={box}
                last={i === volumes.length - 1}
              />
            ))}
          </Group>
        </DialogBody>
      )}
      <DialogFooter>
        <Button variant="ghost" onClick={onKeep}>
          {t("localShare.off.keep")}
        </Button>
        <Button variant="destructive" onClick={onOff}>
          {t("localShare.off.confirm")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
