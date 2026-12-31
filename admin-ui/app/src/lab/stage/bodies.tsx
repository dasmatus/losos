/* What a card shows inside its outline, other than Markdown: a device, a
 * machine on the mesh, a web link, a file in LosOS Cloud. */

import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { File, Link, Monitor } from "@keyline-icons/react";
import { machineOf, replicaTone } from "../canvas/machines";
import { isPicture, pictureUrl } from "../canvas/pack";
import type { CardNode } from "../core";
import type { DeviceKind } from "../devices";
import type { DiagramStore } from "../store";

export function DeviceBody({ n, kind }: { n: CardNode; kind: DeviceKind }) {
  const t = useT();
  const name = (n.text ?? "").replace(/[*_#`]/g, "").split("\n")[0] || t(kind.name);
  return (
    <div className="dg-device">
      <span className="dg-device-icon">
        <KeylineIcon icon={kind.icon} size={22} />
      </span>
      <div className="dg-device-text">
        <b>{name}</b>
        <span>{t(kind.name)}</span>
      </div>
    </div>
  );
}

function machineLine(t: ReturnType<typeof useT>, s: DiagramStore, order: string | undefined): string | null {
  const m = s.machines;
  if (!order) return t("dg.machine.planned");
  const info = m.state === "ready" ? m.machines.find((x) => x.order === order) : undefined;
  if (info) {
    if (info.state === "pending") return t("dg.machine.pending");
    if (info.state === "lapsed") return t("dg.machine.lapsed");
    return info.replicas.length === 0 ? t("dg.machine.preparing") : null;
  }
  return m.state === "ready" ? t("dg.machine.gone") : m.state === "loading" ? "…" : t("dg.machine.unknown");
}

export function MachineBody({ n, s }: { n: CardNode; s: DiagramStore }) {
  const t = useT();
  const m = machineOf(n.losos);
  if (!m) return null;
  const ready = s.machines.state === "ready" ? s.machines : null;
  const info = ready && m.order ? ready.machines.find((x) => x.order === m.order) : undefined;
  const image = info?.imageName ?? (ready && m.image ? (ready.images.find((i) => i.id === m.image)?.name ?? m.image) : m.image);
  const line = machineLine(t, s, m.order);
  return (
    <div className="dg-machine">
      <div className="dg-machine-head">
        <KeylineIcon icon={Monitor} size={16} />
        <b>{info?.name ?? m.name ?? n.text}</b>
      </div>
      {image && <span className="dg-machine-image">{image}</span>}
      {line && <span className="dg-machine-line">{line}</span>}
      {info && info.replicas.length > 0 && (
        <ul className="dg-replicas" aria-label={t("dg.machine.replicas")} data-testid="machine-replicas">
          {info.replicas.map((r) => (
            <li key={r.name}>
              <i className={"tone-" + replicaTone(r.status)} />
              {r.name}
              <span className="dg-replica-status">{r.status}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

export function LinkBody({ n }: { n: CardNode }) {
  const url = n.url ?? "";
  let host = url;
  try {
    host = new URL(url).host || url;
  } catch {
    /* not an address yet */
  }
  return (
    <div className="dg-link">
      <KeylineIcon icon={Link} size={16} />
      <div>
        <b>{host}</b>
        {/^https?:\/\//.test(url) ? (
          <a href={url} target="_blank" rel="noreferrer noopener" data-md-link>
            {url}
          </a>
        ) : (
          <span>{url}</span>
        )}
      </div>
    </div>
  );
}

export function FileBody({ n, s }: { n: CardNode; s: DiagramStore }) {
  const file = n.file ?? "";
  const name = file.slice(file.lastIndexOf("/") + 1);
  const url = s.cloud && isPicture(file) ? pictureUrl(file, { held: s.held, cloudFile: s.cloudFile, elsewhere: (s.live?.from ?? null) !== null }) : null;
  if (url !== null) return <img className="dg-file-img" src={url} alt={name} draggable={false} />;
  return (
    <div className="dg-file">
      <KeylineIcon icon={File} size={16} />
      <div>
        <b>{name || file}</b>
        <span>{file}</span>
      </div>
    </div>
  );
}
