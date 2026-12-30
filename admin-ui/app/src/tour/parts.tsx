/* The pieces every scene draws with: the heading, the caption, a card, a
 * button and a person's round picture.
 *
 * Shared by every scene file, so a heading or a card looks the
 * same in every step. Like the rest of the tour, all of it is SVG
 * presentation attributes and palette classes; see mini-page.tsx for why
 * there is no style attribute. */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import type { IconComponent } from "@/lib/icon";
import { ArrowRight, ArrowUp, Plus } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { clamp, fd } from "./motion";

export interface SceneProps {
  frame: number;
}

/** The width of a scene's content box (mini-page.tsx, CONTENT). */
export const W = 460;

/** A page's title, and on a settings page the button that closes its sections. */
export function Heading({ children, folds = false }: { children: React.ReactNode; folds?: boolean }) {
  const t = useT();
  return (
    <>
      <text x="0" y="14" fontSize="14" fontWeight="600" className="fill-ink">
        {children}
      </text>
      {folds && (
        <text x={W - 2} y="14" fontSize="8.5" textAnchor="end" className="fill-ink">
          {t("folds.closeAll")}
        </text>
      )}
    </>
  );
}

/** A line of plain text over a card. */
export function Caption({ y, children }: { y: number; children: React.ReactNode }) {
  return (
    <text x="2" y={y} fontSize="9" className="fill-ink">
      {children}
    </text>
  );
}

/** The title over a settings section, with the arrow that folds it. */
export function Section({ y, children }: { y: number; children: React.ReactNode }) {
  return (
    <>
      <text x="2" y={y} fontSize="9" className="fill-muted">
        {children}
      </text>
      <g className="text-muted">
        <Glyph icon={ArrowUp} x={W - 12} y={y - 8} size={9} />
      </g>
    </>
  );
}

/** An icon in its small rounded tile, as the sidebar and the Overview's cards draw it. */
export function IconTile({ icon, x, y, size, tone = "accent" }: { icon: IconComponent; x: number; y: number; size: number; tone?: "accent" | "plain" }) {
  const glyph = size * 0.66;
  return (
    <g className={tone === "accent" ? "text-accent" : "text-ink"}>
      <rect x={x} y={y} width={size} height={size} rx={size * 0.24} className={tone === "accent" ? "fill-accent-wash" : "fill-surface"} />
      <Glyph icon={icon} x={x + (size - glyph) / 2} y={y + (size - glyph) / 2} size={glyph} />
    </g>
  );
}

/** A settings row's switch, turned on, at the right edge of its card. */
export function Switch({ y }: { y: number }) {
  return (
    <>
      <rect x={W - 44} y={y} width="28" height="16" rx="8" className="fill-accent" />
      <circle cx={W - 24} cy={y + 8} r="6" className="fill-surface" />
    </>
  );
}

/** A text link that ends in an arrow, right-aligned on `x`. */
export function More({ x, y, label, press = 0 }: { x: number; y: number; label: string; press?: number }) {
  return (
    <g className="text-accent" transform={`translate(${x} ${y}) scale(${1 - 0.08 * press})`}>
      <text x="-13" y="0" fontSize="8.5" fontWeight="500" textAnchor="end" className="fill-accent">
        {label}
      </text>
      <Glyph icon={ArrowRight} x={-10} y={-8} size={9.5} />
    </g>
  );
}

/** The real UI's card: the surface with a one-pixel line, half a pixel in so it lands on the grid. */
export function Panel({ x = 0, y, w = W, h, sunk = false }: { x?: number; y: number; w?: number; h: number; sunk?: boolean }) {
  return (
    <rect
      x={x + 0.5}
      y={y + 0.5}
      width={Math.max(0, w - 1)}
      height={Math.max(0, h - 1)}
      rx="8"
      className={sunk ? "fill-sunk stroke-line" : "fill-surface stroke-line"}
    />
  );
}

/** A small button, centred on (`cx`, `cy`), sunk by `press` (0..1) the way a click looks. */
export function Pill({
  cx,
  cy,
  w,
  label,
  press = 0,
  primary = true,
}: {
  cx: number;
  cy: number;
  w: number;
  label: string;
  press?: number;
  primary?: boolean;
}) {
  return (
    <g transform={`translate(${cx} ${cy}) scale(${1 - 0.06 * press}) translate(${-w / 2} -11)`}>
      <rect x={primary ? 0 : 0.5} y={primary ? 0 : 0.5} width={primary ? w : w - 1} height={primary ? 22 : 21} rx="5" className={primary ? "fill-accent" : "fill-surface stroke-line"} />
      <text x={w / 2} y="14.2" fontSize="9.5" textAnchor="middle" className={primary ? "fill-surface" : "fill-ink"}>
        {label}
      </text>
    </g>
  );
}

/** The page's own button at the right of its title: a plus and what it makes. */
export function AddButton({ label }: { label: string }) {
  const w = label.length * 5 + 36;
  return (
    <g className="text-surface">
      <rect x={W - w} y="-3" width={w} height="22" rx="5" className="fill-accent" />
      <Glyph icon={Plus} x={W - w + 8} y={3} size={10} />
      <text x={W - w / 2 + 7} y="11.4" fontSize="9.5" textAnchor="middle" className="fill-surface">
        {label}
      </text>
    </g>
  );
}

/** A person's round picture: their initial on a coloured disc, the way the UI draws someone with no photo yet. */
export function Face({
  cx,
  cy,
  r,
  initial,
  tone = "accent",
}: {
  cx: number;
  cy: number;
  r: number;
  initial: string;
  tone?: "accent" | "ink" | "warn";
}) {
  const disc = tone === "accent" ? "fill-accent" : tone === "warn" ? "fill-warn" : "fill-ink";
  return (
    <g>
      <circle cx={cx} cy={cy} r={r} className={disc} />
      <text x={cx} y={cy + r * 0.36} fontSize={r * 1.05} fontWeight="600" textAnchor="middle" className="fill-surface">
        {initial}
      </text>
    </g>
  );
}

/** How many letters of `text` are typed by frame `f`, starting at `from`, one every `every` frames. */
export function typed(f: number, from: number, text: string, every = 4): string {
  return text.slice(0, clamp(fd((f - from) / every), 0, text.length));
}
