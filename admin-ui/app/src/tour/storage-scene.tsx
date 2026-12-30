/* The Storage step: the disk's meter, read one part at a time, over the rows
 * that make more room. Same rules as the other scenes (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { Hatch, useSvgId } from "./glyph";
import { BEAT, E, hold, mix } from "./motion";
import { Heading, Pill, Section, W, type SceneProps } from "./parts";

/** The disk in the picture, in GB: the box the handbook's pictures show. */
enum Disk {
  Total = 480,
  Yours = 131,
  Lent = 96,
}

export function StorageScene({ frame: f }: SceneProps) {
  const t = useT();
  const hatch = useSvgId("tour-hatch");
  const free = Disk.Total - Disk.Yours - Disk.Lent;
  const track = { x: 16, y: 60, w: W - 32, h: 9 };
  const wYours = (track.w * Disk.Yours) / Disk.Total;
  const wLent = (track.w * Disk.Lent) / Disk.Total;

  // A beat in, the meter is read part by part, two beats each: yours, lent, free.
  const part = (i: number) => hold(f, BEAT + i * 2 * BEAT, BEAT + (i + 1) * 2 * BEAT - 4, 12, E.ui);
  const parts: readonly [number, number, number] = [part(0), part(1), part(2)];
  const any = Math.max(...parts);
  const dim = (i: 0 | 1 | 2) => mix(1, 0.3, any - parts[i]);
  const lift = (i: 0 | 1 | 2) => 2.5 * parts[i];

  // Laid out left to right by an estimate of each item's width (a 9.5 px
  // sans averages about 5.3 px a character, the mono figures 5.7).
  const items = [
    { key: "yours", label: t("settings.capacity.yours"), size: Disk.Yours },
    { key: "lent", label: t("settings.capacity.lent"), size: Disk.Lent },
    { key: "free", label: t("settings.capacity.free"), size: free },
  ];
  let cursor = 16;
  const legend = items.map((item) => {
    const x = cursor;
    cursor += 11 + item.label.length * 5.3 + 5 + `${item.size} GB`.length * 5.7 + 18;
    return { ...item, x };
  });

  return (
    <>
      <defs>
        <Hatch id={hatch} />
      </defs>
      <Heading folds>{t("shell.nav.storage")}</Heading>
      <Section y={36}>{t("panes.storage.disk")}</Section>
      <rect x="0.5" y="42.5" width={W - 1} height="152" rx="8" className="fill-surface stroke-line" />

      <rect x={track.x} y={track.y} width={track.w} height={track.h} rx="4.5" className="fill-sunk" opacity={dim(2)} />
      <rect
        x={track.x + wYours + wLent}
        y={track.y - lift(2)}
        width={track.w - wYours - wLent}
        height={track.h + 2 * lift(2)}
        rx="4.5"
        fill="none"
        strokeWidth="1.2"
        className="stroke-accent"
        opacity={parts[2]}
      />
      <rect x={track.x + wYours - 4} y={track.y - lift(1)} width={wLent + 4} height={track.h + 2 * lift(1)} fill={`url(#${hatch})`} opacity={dim(1)} />
      <rect x={track.x} y={track.y - lift(0)} width={wYours} height={track.h + 2 * lift(0)} rx="4.5" className="fill-accent" opacity={dim(0)} />
      <rect x={track.x + wYours - 4.5} y={track.y - lift(0)} width="4.5" height={track.h + 2 * lift(0)} className="fill-accent" opacity={dim(0)} />

      {legend.map((item, i) => (
        <g key={item.key} opacity={dim(i as 0 | 1 | 2)}>
          {item.key === "yours" && <rect x={item.x} y="85" width="7" height="7" rx="2" className="fill-accent" />}
          {item.key === "lent" && <rect x={item.x} y="85" width="7" height="7" rx="2" fill={`url(#${hatch})`} />}
          {item.key === "free" && <rect x={item.x + 0.5} y="85.5" width="6" height="6" rx="2" className="fill-sunk stroke-line" />}
          <text x={item.x + 11} y="91.5" fontSize="9.5" className="fill-muted">
            {item.label}
            <tspan dx="5" className="fill-ink font-mono">
              {item.size} GB
            </tspan>
          </text>
        </g>
      ))}
      <text x={W - 16} y="91.5" fontSize="9" textAnchor="end" className="fill-muted">
        {t("settings.capacity.total", { total: `${Disk.Total} GB` })}
      </text>

      <DiskRow y={108} title={t("panes.storage.held.title")} value="48 GB" button={t("panes.storage.useReserve")} />
      <DiskRow y={151} title={t("panes.storage.addDisk.row.title")} button={t("panes.storage.addDisk.button")} />
    </>
  );
}

/** A row under the meter: what it is, how much, and the button that acts on it. */
function DiskRow({ y, title, value = "", button }: { y: number; title: string; value?: string; button: string }) {
  const w = Math.max(78, button.length * 4.9 + 16);
  return (
    <>
      <line x1="1" y1={y + 0.5} x2={W - 1} y2={y + 0.5} className="stroke-hair" />
      <text x="16" y={y + 25} fontSize="10" className="fill-ink">
        {title}
      </text>
      <text x={W - 26 - w} y={y + 25} fontSize="9" textAnchor="end" className="fill-muted font-mono">
        {value}
      </text>
      <Pill cx={W - 16 - w / 2} cy={y + 21.5} w={w} label={button} primary={false} />
    </>
  );
}
