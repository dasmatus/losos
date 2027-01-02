import { Badge } from "@/components/ui/badge";
import { useT } from "@/lib/i18n-react";
import { formatBytes } from "./format";
import type { StorageBox, StorageState, StorageVolume } from "./mesh-storage-api";
import { Row, RowText, RowValue } from "./rows";

/* The rows of Combined storage: one per box with what it adds, one per
 * volume with where its copies are. */

function badgeOf(state: StorageState): "ok" | "warn" | "crit" {
  return state === "ready" ? "ok" : state === "degraded" ? "warn" : "crit";
}

export function BoxRow({ box, here }: { box: StorageBox; here: boolean }) {
  const t = useT();
  const sizes = { used: formatBytes(box.used), free: formatBytes(box.free) };
  return (
    <Row data-box={box.name} data-box-on={box.on ? "yes" : "no"}>
      <RowText
        title={
          <span className="inline-flex flex-wrap items-center gap-2">
            {box.name}
            {here && <Badge>{t("meshStorage.thisBox")}</Badge>}
            {box.pooled && <Badge>{t("hive.pooled")}</Badge>}
          </span>
        }
        detail={box.on ? t(box.shares ? "meshStorage.box.sizes" : "meshStorage.box.keeps", sizes) : undefined}
      />
      {!box.on ? (
        <Badge variant="warn">{t("meshStorage.box.off")}</Badge>
      ) : box.shares ? (
        <RowValue className="text-ink">{formatBytes(box.free + box.used)}</RowValue>
      ) : (
        <Badge>{t("meshStorage.box.notSharing")}</Badge>
      )}
    </Row>
  );
}

/** `owned` names the volume's account, for when another has one of this name. */
export function VolumeRow({ volume, owned }: { volume: StorageVolume; owned: boolean }) {
  const t = useT();
  const where = [
    t("meshStorage.volume.size", { size: formatBytes(volume.size) }),
    t("meshStorage.volume.on", { boxes: volume.boxes.join(", ") }),
  ];
  if (owned) where.unshift(t("meshStorage.volume.account", { account: volume.account }));
  if (volume.mountedOn !== null) where.push(t("meshStorage.volume.used", { box: volume.mountedOn }));
  return (
    <Row data-volume={`${volume.account}.${volume.name}`} data-volume-state={volume.state}>
      <RowText title={volume.name} hint={t(`meshStorage.state.${volume.state}`)} detail={where.join(" · ")} />
      <Badge variant={badgeOf(volume.state)}>
        {t("meshStorage.volume.copies", { current: volume.current.length, count: volume.boxes.length })}
      </Badge>
    </Row>
  );
}
