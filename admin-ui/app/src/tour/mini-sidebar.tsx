/* The miniature's sidebar: the real one (components/app-sidebar.tsx) drawn
 * small, flush with the left edge and the whole height of the picture: the
 * box and its two buttons at the head, the entries this person has, each
 * with its icon in a tile, and their own card at the foot.
 *
 * Which entries are drawn is the tour's business (steps.ts), in the real
 * sidebar's order, so the teal pill only ever travels down it. How each one
 * looks is mini-entries.ts. See mini-page.tsx for why everything here is an
 * SVG attribute or a palette class and never a style attribute. */

import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { ArrowDown, ArrowRight, Bell, CircleCheck, PanelLeft, Search } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { entryLook, foldRuns, type MiniEntry } from "./mini-entries";
import { Face } from "./parts";

export type { MiniEntry } from "./mini-entries";

/** Where the sidebar's parts sit, in the miniature's units. */
export enum Rail {
  Width = 152,
  Top = 40,
  Row = 17,
  Tile = 12,
  Foot = 321,
  FootHeight = 32,
  FootWidth = 120,
}

/** The pill's place on `id`: a row of the list, or the person's card at the foot. */
export function pillFor(entries: readonly MiniEntry[], id: MiniEntry): { x: number; y: number; w: number; h: number } {
  if (id === "person") return { x: 6, y: Rail.Foot - 1, w: Rail.FootWidth, h: Rail.FootHeight };
  const index = Math.max(0, entries.indexOf(id));
  const { sub } = entryLook(id);
  return { x: sub ? 22 : 5, y: Rail.Top + index * Rail.Row, w: Rail.Width - (sub ? 27 : 10), h: Rail.Row - 1 };
}

/** The person's card at the foot: their picture, their name and the name they sign in with. */
function MiniPerson({ person, active }: { person: string; active: boolean }) {
  return (
    <>
      <Face cx={20} cy={Rail.Foot + 16} r={8} initial={person.slice(0, 1)} tone={person === "Matus" ? "accent" : "warn"} />
      <text x="34" y={Rail.Foot + 14.5} fontSize="9" fontWeight="500" className={active ? "fill-surface" : "fill-ink"}>
        {person}
      </text>
      <g className={active ? "text-surface" : "text-ok"}>
        <Glyph icon={CircleCheck} x={37 + person.length * 5} y={Rail.Foot + 7} size={8.5} />
      </g>
      <text x="34" y={Rail.Foot + 24.5} fontSize="7.5" className={active ? "fill-surface" : "fill-muted"}>
        {person.toLowerCase()}
      </text>
    </>
  );
}

/** The sidebar's rows, in ink or (`active`) in the pill's own colours. */
export function MiniEntries({ entries, person, active }: { entries: readonly MiniEntry[]; person: string; active: boolean }) {
  const t = useT();
  return (
    <g>
      <MiniPerson person={person} active={active} />
      {entries.map((id, index) => {
        if (id === "person") return null;
        const look = entryLook(id);
        const y = Rail.Top + index * Rail.Row;
        const left = look.sub ? 27 : 10;
        const open = entries[index + 1] !== undefined && entryLook(entries[index + 1] as MiniEntry).sub;
        return (
          <g key={id}>
            <g className={active ? "text-accent" : "text-ink"}>
              <rect x={left} y={y + 3} width={Rail.Tile} height={Rail.Tile} rx="3" className={active ? "fill-accent-wash" : "fill-surface"} />
              <Glyph icon={look.icon} x={left + 2} y={y + 5} size={8} />
            </g>
            <text x={left + 17} y={y + 12.2} fontSize="9" className={active ? "fill-surface" : "fill-ink"}>
              {t(look.label)}
            </text>
            {look.fold && (
              <g className={active ? "text-surface" : "text-ink"}>
                <Glyph icon={open ? ArrowDown : ArrowRight} x={Rail.Width - 19} y={y + 4.5} size={9} />
              </g>
            )}
          </g>
        );
      })}
    </g>
  );
}

/** The sidebar's frame: the panel, the box and its buttons at the head, a guide line down each open fold, the card and the bell at the foot. */
export function MiniRail({ entries }: { entries: readonly MiniEntry[] }) {
  const t = useT();
  const logo = logoFor();
  return (
    <>
      <rect width={Rail.Width} height="360" className="fill-sunk" />
      <line x1={Rail.Width + 0.5} y1="0" x2={Rail.Width + 0.5} y2="360" className="stroke-line" strokeWidth="1" />
      <image href={logo.url} x="8" y="9" width="20" height="20" />
      <text x="34" y="18" fontSize="9.5" fontWeight="600" className="fill-ink">
        mattbox
      </text>
      <circle cx="36.5" cy="25.5" r="2" className="fill-ok" />
      <text x="42" y="28" fontSize="7.5" className="fill-muted">
        {t("home.header.answering")}
      </text>
      <g className="text-ink">
        <Glyph icon={Search} x={Rail.Width - 40} y={14} size={10} />
        <Glyph icon={PanelLeft} x={Rail.Width - 20} y={14} size={10} />
      </g>
      {foldRuns(entries).map(({ first, last }) => (
        <line key={first} x1="16" y1={Rail.Top + first * Rail.Row} x2="16" y2={Rail.Top + (last + 1) * Rail.Row - 2} className="stroke-line" strokeWidth="1" />
      ))}
      <line x1="0" y1={Rail.Foot - 5.5} x2={Rail.Width} y2={Rail.Foot - 5.5} className="stroke-line" />
      <rect x="6.5" y={Rail.Foot + 0.5} width={Rail.FootWidth - 1} height={Rail.FootHeight - 1} rx="5" className="fill-surface stroke-line" />
      <g className="text-ink">
        <Glyph icon={Bell} x={Rail.Width - 20} y={Rail.Foot + 11} size={10} />
      </g>
    </>
  );
}
