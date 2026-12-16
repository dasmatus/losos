/* Snapping while a card moves or changes size: an edge or the middle of the
 * moving card lands on an edge or the middle of another card within a few
 * screen pixels, and a guide line shows which. Alt held while dragging
 * turns it off. */

import type { Rect } from "../core";

export interface Guide {
  axis: "x" | "y";
  /** Where the line is, across its axis. */
  at: number;
  from: number;
  to: number;
}

type Axis = "x" | "y";

/** How near, in screen pixels, a line must come to snap. */
enum Reach {
  Pixels = 6,
}

export class Snapper {
  private readonly reach: number;

  constructor(
    private readonly others: readonly Rect[],
    zoom: number,
  ) {
    this.reach = Reach.Pixels / zoom;
  }

  /** Start, middle and end of a rectangle along an axis. */
  private lines(r: Rect, axis: Axis): number[] {
    const [start, size] = axis === "x" ? [r.x, r.width] : [r.y, r.height];
    return [start, start + size / 2, start + size];
  }

  /** The smallest shift along `axis` that lines one of `mine` up with another card. */
  private nearest(mine: number[], axis: Axis): { shift: number; at: number } | null {
    let best: { shift: number; at: number } | null = null;
    for (const o of this.others) {
      for (const theirs of this.lines(o, axis)) {
        for (const m of mine) {
          const shift = theirs - m;
          if (Math.abs(shift) <= this.reach && (!best || Math.abs(shift) < Math.abs(best.shift))) best = { shift, at: theirs };
        }
      }
    }
    return best;
  }

  /** The guide along `axis` at `at`, spanning every card that touches it. */
  private guide(axis: Axis, at: number, moved: Rect): Guide {
    const across: Axis = axis === "x" ? "y" : "x";
    const touching = [moved, ...this.others.filter((o) => this.lines(o, axis).some((v) => Math.abs(v - at) < 0.5))];
    const ends = touching.flatMap((r) => {
      const l = this.lines(r, across);
      return [l[0]!, l[2]!];
    });
    return { axis, at, from: Math.min(...ends), to: Math.max(...ends) };
  }

  /** A moved rectangle's shift to the nearest lines, and the guides. */
  move(r: Rect): { dx: number; dy: number; guides: Guide[] } {
    const sx = this.nearest(this.lines(r, "x"), "x");
    const sy = this.nearest(this.lines(r, "y"), "y");
    const dx = sx?.shift ?? 0;
    const dy = sy?.shift ?? 0;
    const moved = { ...r, x: r.x + dx, y: r.y + dy };
    const guides: Guide[] = [];
    if (sx) guides.push(this.guide("x", sx.at, moved));
    if (sy) guides.push(this.guide("y", sy.at, moved));
    return { dx, dy, guides };
  }

  /** One edge being dragged: where it lands and its guide, if it snapped. */
  edge(value: number, axis: Axis, r: Rect): { value: number; guide: Guide | null } {
    const s = this.nearest([value], axis);
    if (!s) return { value, guide: null };
    return { value: value + s.shift, guide: this.guide(axis, s.at, r) };
  }
}
