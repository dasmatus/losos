/* The miniature's sidebar: the real one (components/app-sidebar.tsx) drawn
 * small, flush with the left edge and the whole height of the picture, with
 * the box's name at its head, the search field under it, the entries this
 * person has and their own row at its foot.
 *
 * Only the entries a step of this tour lives in are drawn, in the real
 * sidebar's order, so the teal pill only ever travels down it. Which ones
 * those are is the tour's business (steps.ts); this file draws a list it is
 * given. See mini-page.tsx for why everything here is an SVG attribute or a
 * palette class and never a style attribute. */

import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import type { IconComponent } from "@/lib/icon";
import { logoFor } from "@/lib/logo";
import { paneById } from "@/screens/settings/panes";
import { FileText, GitBranch, Grid2x2, HardDrive, Home, Message, Search, Settings, Share } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { Face } from "./parts";

/** The sidebar entries the miniature can draw, in the real sidebar's order. */
export type MiniEntry =
  | "overview"
  | "apps"
  | "documents"
  | "repos"
  | "storage"
  | "mesh"
  | "market"
  | "chat"
  | "settings"
  | "network"
  | "look"
  | "account"
  | "users"
  | "history"
  | "about"
  | "person";

/** Where the sidebar's parts sit, in the miniature's units. */
export enum Rail {
  Width = 152,
  Top = 66,
  Row = 17,
  Foot = 330,
}

interface EntryLook {
  label: MessageKey;
  icon: IconComponent;
  /** Under the entry above it, as the real sidebar shows an open fold. */
  sub: boolean;
  /** Settings is a fold: a chevron, never the current entry. */
  fold: boolean;
}

/** How each entry looks: its label, its icon and its depth. */
function entryLook(id: Exclude<MiniEntry, "person">): EntryLook {
  const top = (label: MessageKey, icon: IconComponent): EntryLook => ({ label, icon, sub: false, fold: false });
  const pane = (pane: Parameters<typeof paneById>[0]): EntryLook => ({
    label: paneById(pane).labelKey,
    icon: paneById(pane).icon,
    sub: true,
    fold: false,
  });
  switch (id) {
    case "overview":
      return top("shell.nav.overview", Home);
    case "apps":
      return top("shell.nav.apps", Grid2x2);
    case "documents":
      return top("office.files.title", FileText);
    case "repos":
      return top("shell.nav.git", GitBranch);
    case "storage":
      return top("shell.nav.storage", HardDrive);
    case "mesh":
      return top("shell.nav.mesh", Share);
    case "chat":
      return top("shell.nav.chat", Message);
    case "settings":
      return { label: "shell.nav.settings", icon: Settings, sub: false, fold: true };
    default:
      return pane(id);
  }
}

/** The pill's place on `id`: a row of the list, or the person's row at the foot. */
export function pillFor(entries: readonly MiniEntry[], id: MiniEntry): { x: number; y: number; w: number; h: number } {
  if (id === "person") return { x: 6, y: Rail.Foot - 4, w: Rail.Width - 12, h: 22 };
  const index = Math.max(0, entries.indexOf(id));
  const sub = entryLook(id).sub;
  const w = sub ? Rail.Width - 28 : Rail.Width - 12;
  return { x: sub ? 22 : 6, y: Rail.Top + index * Rail.Row, w, h: Rail.Row - 2 };
}

/** The sidebar's labels, in ink or (`active`) in the pill's own colour. */
export function MiniEntries({ entries, person, active }: { entries: readonly MiniEntry[]; person: string; active: boolean }) {
  const t = useT();
  const ink = active ? "fill-surface" : "fill-ink";
  return (
    <g className={active ? "text-surface" : "text-ink"}>
      <Face cx={20} cy={Rail.Foot + 7} r={6.5} initial={person.slice(0, 1)} tone={person === "Matus" ? "accent" : "warn"} />
      <text x="32" y={Rail.Foot + 10} fontSize="9" className={ink}>
        {person}
      </text>
      {entries.map((id, index) => {
        if (id === "person") return null;
        const look = entryLook(id);
        const y = Rail.Top + index * Rail.Row;
        const left = look.sub ? 30 : 14;
        return (
          <g key={id}>
            <Glyph icon={look.icon} x={left} y={y + 3.5} size={10} />
            <text x={left + 15} y={y + 11.8} fontSize="9" className={ink}>
              {t(look.label)}
            </text>
            {look.fold && (
              <path
                d={`M ${Rail.Width - 16} ${y + 7} l 2.5 2.5 l 2.5 -2.5`}
                fill="none"
                strokeWidth="1"
                strokeLinecap="round"
                strokeLinejoin="round"
                className={active ? "stroke-surface" : "stroke-muted"}
              />
            )}
          </g>
        );
      })}
    </g>
  );
}

/** The sidebar's frame: the panel, the box at its head, the search field, the fold's guide line and the line above the person at its foot. */
export function MiniRail({ entries }: { entries: readonly MiniEntry[] }) {
  const t = useT();
  const logo = logoFor();
  const subs = entries.map((id, index) => ({ id, index })).filter(({ id }) => id !== "person" && entryLook(id).sub);
  const first = subs[0]?.index;
  const last = subs.at(-1)?.index;
  return (
    <>
      <rect width={Rail.Width} height="360" className="fill-sunk" />
      <line x1={Rail.Width + 0.5} y1="0" x2={Rail.Width + 0.5} y2="360" className="stroke-line" strokeWidth="1" />
      <image href={logo.url} x="10" y="10" width="20" height="20" />
      <text x="36" y="19" fontSize="10" fontWeight="600" className="fill-ink font-mono">
        mattbox
      </text>
      <circle cx="38.5" cy="26.5" r="2" className="fill-ok" />
      <text x="44" y="29" fontSize="7.5" className="fill-muted">
        {t("home.header.answering")}
      </text>
      <rect x="8.5" y="38.5" width={Rail.Width - 17} height="18" rx="5" className="fill-surface stroke-line" />
      <g className="text-muted">
        <Glyph icon={Search} x={14} y={42.5} size={10} />
      </g>
      <text x="29" y="50.5" fontSize="8.5" className="fill-muted">
        {t("palette.title")}
      </text>
      {first !== undefined && last !== undefined && (
        <line
          x1="20.5"
          y1={Rail.Top + first * Rail.Row}
          x2="20.5"
          y2={Rail.Top + (last + 1) * Rail.Row - 3}
          className="stroke-line"
          strokeWidth="1"
        />
      )}
      <line x1="8" y1={Rail.Foot - 6.5} x2={Rail.Width - 8} y2={Rail.Foot - 6.5} className="stroke-hair" />
    </>
  );
}
