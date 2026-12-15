/* The miniature of this page every tour scene is drawn inside.
 *
 * It is the tour's one constant: the same sidebar as the real page, flush
 * with the left edge, and its teal pill travelling down it from step to
 * step, so each step says where its feature lives as well as what it does.
 * The sidebar is mini-sidebar.tsx; the area on the right is the scene's own
 * (scenes.tsx and the files beside it).
 *
 * All of it is SVG with presentation attributes and Tailwind classes. No
 * style attribute anywhere: the admin CSP (`style-src 'self'`) refuses
 * those, and an SVG attribute such as `transform` or `opacity` is not one.
 * Colours are the palette's classes (fill-ink, stroke-line, fill-accent), so
 * the miniature follows the light and dark themes with the page around it. */

import * as React from "react";
import { useSvgId } from "./glyph";
import { MiniEntries, MiniRail, pillFor, type MiniEntry } from "./mini-sidebar";
import { E, mix, prog } from "./motion";

export type { MiniEntry } from "./mini-sidebar";

/** The picture's size, and where a scene's content sits in it (460 by 304). */
export enum View {
  Width = 640,
  Height = 360,
  ContentX = 166,
  ContentY = 30,
  ContentWidth = 460,
  ContentHeight = 304,
  /** Frames over which the pill and the content settle after a step changes. */
  Arrival = 36,
}

export interface MiniPageProps {
  /** The sidebar's entries for this person and this box, in order. */
  entries: readonly MiniEntry[];
  /** Who the miniature is signed in as, at the sidebar's foot. */
  person: string;
  /** The entry the pill rests on. */
  entry: MiniEntry;
  /** The entry it is arriving from, while `arrival` runs. */
  from: MiniEntry;
  /** Frames since the step changed. */
  arrival: number;
  children: React.ReactNode;
}

export function MiniPage({ entries, person, entry, from, arrival, children }: MiniPageProps) {
  const clip = useSvgId("tour-pill");
  const a = pillFor(entries, from);
  const b = pillFor(entries, entry);
  const move = prog(arrival, 0, 30, E.glide);
  const pill = { x: mix(a.x, b.x, move), y: mix(a.y, b.y, move), w: mix(a.w, b.w, move), h: mix(a.h, b.h, move) };
  // The content arrives as the pill lands: a short rise in from the right.
  const enter = prog(arrival, 6, View.Arrival, E.out);
  const shift = mix(10, 0, enter);

  return (
    <>
      <defs>
        <clipPath id={clip}>
          <rect x={pill.x} y={pill.y + 1} width={pill.w} height={pill.h} rx="5" />
        </clipPath>
      </defs>
      <rect width={View.Width} height={View.Height} className="fill-ground" />
      <MiniRail entries={entries} />
      <MiniEntries entries={entries} person={person} active={false} />
      <rect x={pill.x} y={pill.y + 1} width={pill.w} height={pill.h} rx="5" className="fill-accent" />
      {/* The same labels again in the pill's own colour, clipped to the pill,
          so an entry turns over exactly where the pill's edge crosses it. */}
      <g clipPath={`url(#${clip})`}>
        <MiniEntries entries={entries} person={person} active />
      </g>
      <g transform={`translate(${View.ContentX + shift} ${View.ContentY})`} opacity={enter}>
        {children}
      </g>
    </>
  );
}
