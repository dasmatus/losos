/* The Mesh step: a day goes by, and at night the box lends itself to its
 * edge gateway. Same rules as the other scenes (overview-scene.tsx). */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { describeWindow } from "@/screens/settings/window";
import { Hatch, useSvgId } from "./glyph";
import { BAR, E, clamp } from "./motion";
import { Heading, Panel, Section, Switch, W, type SceneProps } from "./parts";

/** The hours the box lends itself. */
enum Window {
  Start = 23,
  End = 7,
}

function inWindow(hour: number): boolean {
  const h = ((hour % 24) + 24) % 24;
  return h >= Window.Start || h < Window.End;
}

export function MeshScene({ frame: f }: SceneProps) {
  const t = useT();
  const hatch = useSvgId("tour-hatch");
  const clip = useSvgId("tour-strip");
  const length = 4 * BAR;

  // The day drifts past the fixed "now" line: noon at frame 0, noon again
  // at the end of the loop, midnight in the middle.
  const now = 12 + (24 * f) / length;
  const strip = { x: 16, y: 212, w: W - 32, h: 22 };
  const cell = strip.w / 24;
  const shift = (24 * f) / length; // hours the strip has moved
  const marker = strip.x + strip.w / 2;

  // How lent the box is: eased in over the window's first hour, out over the hour after it ends.
  const into = now - (Window.Start + (now < Window.Start ? -24 : 0));
  const span = (Window.End - Window.Start + 24) % 24;
  const lending = E.smooth(clamp(into)) * E.smooth(clamp(span + 1 - into));

  const hh = Math.floor(now) % 24;
  const mm = Math.floor((now % 1) * 6) * 10;
  const clock = `${String(hh).padStart(2, "0")}:${String(mm).padStart(2, "0")}`;

  // The edge's row: its bars and name, the work travelling to it, its state.
  const lineY = 61;
  const x1 = 156;
  const x2 = W - 100;
  const gap = 46;
  const travel = (f * 1.1) % gap;

  const cells: React.ReactNode[] = [];
  for (let h = -1; h <= 25; h++) {
    const hour = Math.floor(shift) + h;
    const x = strip.x + (hour - shift) * cell;
    cells.push(
      <rect
        key={hour}
        x={x + 0.6}
        y={strip.y}
        width={cell - 1.2}
        height={strip.h}
        rx="1.5"
        fill={inWindow(hour) ? `url(#${hatch})` : undefined}
        className={inWindow(hour) ? undefined : "fill-sunk"}
      />,
    );
    if (hour % 6 === 0) {
      cells.push(
        <text key={`l${hour}`} x={x + 2} y={strip.y + strip.h + 10} fontSize="8" className="fill-faint font-mono">
          {String(((hour % 24) + 24) % 24).padStart(2, "0")}
        </text>,
      );
    }
  }

  return (
    <>
      <defs>
        <Hatch id={hatch} />
        <clipPath id={clip}>
          <rect x={strip.x} y={strip.y - 2} width={strip.w} height={strip.h + 16} />
        </clipPath>
      </defs>
      <Heading folds>{t("shell.nav.mesh")}</Heading>
      <Section y={36}>{t("panes.mesh.edge.title")}</Section>
      <Panel y={42} h={38} />
      {[3, 5, 8, 11].map((h, i) => (
        <rect key={h} x={16 + i * 3.5} y={66 - h} width="2.2" height={h} rx="0.8" className="fill-ink" />
      ))}
      <text x="38" y="64.5" fontSize="9.5" className="fill-ink">
        losos-edge.dasmat.us
      </text>
      <line x1={x1} y1={lineY} x2={x2} y2={lineY} strokeWidth="1.5" className="stroke-accent" opacity={lending * 0.5} />
      <g opacity={lending}>
        {Array.from({ length: Math.ceil((x2 - x1) / gap) + 1 }, (_, i) => {
          const x = x2 - 12 - travel - i * gap + gap;
          if (x < x1 + 2 || x > x2 - 14) return null;
          return <rect key={i} x={x} y={lineY - 3.5} width="12" height="7" rx="2" fill={`url(#${hatch})`} />;
        })}
        <rect x={W - 92} y="52" width="76" height="18" rx="9" className="fill-accent-wash" />
        <text x={W - 54} y="64.2" fontSize="9" textAnchor="middle" className="fill-accent">
          {t("tour.scene.lending")}
        </text>
      </g>
      <text x={W - 16} y="64.5" fontSize="9" textAnchor="end" className="fill-muted font-mono" opacity={1 - lending}>
        {t("panes.mesh.edge.trusted")}
      </text>

      <Section y={98}>{t("panes.mesh.local.title")}</Section>
      <Panel y={104} h={32} />
      <text x="16" y="123.5" fontSize="10" className="fill-ink">
        {t("panes.mesh.local.switch")}
      </text>
      <Switch y={112} />

      <Section y={154}>{t("panes.mesh.spareTime")}</Section>
      <Panel y={160} h={114} />
      <text x="16" y="180" fontSize="10" className="fill-ink">
        {t("panes.mesh.lend")}
      </text>
      <Switch y={168} />
      <line x1="1" y1="191.5" x2={W - 1} y2="191.5" className="stroke-hair" />

      <g clipPath={`url(#${clip})`}>{cells}</g>
      <line x1={marker} y1={strip.y - 6} x2={marker} y2={strip.y + strip.h + 3} strokeWidth="1.2" className="stroke-ink" />
      <text x={marker} y={strip.y - 9} fontSize="8.5" textAnchor="middle" className="fill-ink font-mono">
        {clock}
      </text>
      <text x="16" y={strip.y + strip.h + 29} fontSize="9" className="fill-ink">
        {describeWindow("23:00", "07:00")}
      </text>
    </>
  );
}
