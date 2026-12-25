import * as React from "react";

import { Badge } from "@/components/ui/badge";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { formatBytes } from "./format";
import { StorageBar } from "./mesh-storage-bar";
import { getMeshStorage, type CombinedStorage } from "./mesh-storage-api";
import { BoxRow, VolumeRow } from "./mesh-storage-rows";
import { Group, GroupCaption, PaneSection, Row, RowText, RowValue, StackRow } from "./rows";

/* Storage › Combined storage: the storage this box has together
 * with its paired boxes, what each of them adds, and the volumes on it. It
 * is there by itself once a box is paired and the mesh is on. "Room for new
 * data" is the honest figure: every piece is kept in several copies, so far
 * less fits than the boxes have free. */

enum Pace {
  Recheck = 15_000,
}

/** The last picture the box gave, and whether a later question went
 *  unanswered since. */
function useMeshStorage(locked: boolean): { view: CombinedStorage | null; old: boolean } {
  const [view, setView] = React.useState<CombinedStorage | null>(null);
  const [old, setOld] = React.useState(false);
  React.useEffect(() => {
    if (locked) return;
    const ctl = new AbortController();
    let timer = 0;
    // The next question waits for the answer: a box that is off takes seconds.
    const ask = async () => {
      try {
        const next = await getMeshStorage(ctl.signal);
        if (ctl.signal.aborted) return;
        setView(next.on === true ? next : null);
        setOld(false);
      } catch {
        if (ctl.signal.aborted) return;
        setOld(true);
      }
      timer = window.setTimeout(() => void ask(), Pace.Recheck);
    };
    void ask();
    return () => {
      ctl.abort();
      window.clearTimeout(timer);
    };
  }, [locked]);
  return { view, old };
}

export function MeshStorage({ locked }: { locked: boolean }) {
  const t = useT();
  const me = useMe();
  // The figures are for administrators; the Storage page has other readers.
  const closed = locked || (me !== null && !me.admin);
  const { view, old } = useMeshStorage(closed);
  if (closed || view === null || view.boxes.length < 2) return null;
  const full = view.room === 0;
  const sameName = (name: string) => view.volumes.filter((volume) => volume.name === name).length > 1;
  return (
    <PaneSection
      data-testid="mesh-storage"
      data-mesh-storage={view.state}
      data-storage-old={old ? "yes" : undefined}
      title={t("meshStorage.title")}
      hint={t("meshStorage.caption")}
    >
      <Group>
        <StackRow>
          <div className="flex items-baseline justify-between gap-4">
            <p className="numeric text-[22px] leading-tight font-semibold" data-storage="total">
              {formatBytes(view.total)}
            </p>
            {old ? (
              <Badge variant="warn">{t("meshStorage.old")}</Badge>
            ) : (
              <RowValue className="text-ink">
                {t("meshStorage.sizes", { used: formatBytes(view.used), free: formatBytes(view.free) })}
              </RowValue>
            )}
          </div>
          <StorageBar view={view} />
        </StackRow>
        <Row>
          <RowText title={t("meshStorage.room")} hint={t(full ? "meshStorage.noRoomHint" : "meshStorage.roomHint", { count: view.copies })} />
          <RowValue className="text-ink" data-storage="room">
            {full
              ? t("meshStorage.noRoom")
              : t("meshStorage.roomValue", { room: formatBytes(view.room), count: view.copies })}
          </RowValue>
        </Row>
        {view.boxes.map((box) => (
          <BoxRow key={box.name} box={box} here={box.name === view.thisBox} />
        ))}
        {view.volumes.map((volume) => (
          <VolumeRow key={`${volume.account}.${volume.name}`} volume={volume} owned={sameName(volume.name)} />
        ))}
      </Group>
      <GroupCaption>{t("meshStorage.caption")}</GroupCaption>
    </PaneSection>
  );
}
