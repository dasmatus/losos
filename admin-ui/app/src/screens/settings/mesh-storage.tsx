import { Badge } from "@/components/ui/badge";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { formatBytes } from "./format";
import { partRead, usePartRead } from "./box-read";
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

interface Picture {
  view: CombinedStorage | null;
  /** The last question went unanswered. */
  old: boolean;
}

/** The last picture the box gave. A box that is off takes seconds, so the
 *  next question waits for the answer. */
export const meshStorageRead = partRead<Picture>("mesh storage", {
  ask: async () => {
    const view = await getMeshStorage();
    return { view: view.on === true ? view : null, old: false };
  },
  refused: (_error, last) => ({ view: last?.view ?? null, old: true }),
  next: () => Pace.Recheck,
});

/** The figures are for administrators; the Storage page has other readers. */
export function MeshStorage() {
  const me = useMe();
  return me !== null && !me.admin ? null : <Combined />;
}

function Combined() {
  const t = useT();
  const { state } = usePartRead(meshStorageRead);
  const view = state?.view ?? null;
  if (view === null || view.boxes.length < 2) return null;
  const full = view.room === 0;
  const sameName = (name: string) => view.volumes.filter((volume) => volume.name === name).length > 1;
  return (
    <PaneSection
      data-testid="mesh-storage"
      data-mesh-storage={view.state}
      data-storage-old={state?.old ? "yes" : undefined}
      title={t("meshStorage.title")}
      hint={t("meshStorage.caption")}
    >
      <Group>
        <StackRow>
          <div className="flex items-baseline justify-between gap-4">
            <p className="numeric text-[22px] leading-tight font-semibold" data-storage="total">
              {formatBytes(view.total)}
            </p>
            {state?.old ? (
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
