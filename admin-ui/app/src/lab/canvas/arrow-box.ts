/* The room an arrow takes on the canvas, its label included: a curve can
 * bend past both of its cards, so what frames a whole diagram (the exported
 * picture, Shift+1) counts the arrows as well as the cards. */

import type { ArrowEdge, Rect } from "../core";
import { measure } from "./export-text";

/** Points looked at along each curve, and the size a label is set at. */
enum Look {
  Steps = 32,
  LabelSize = 13,
}

type Point = [number, number];

function bezier(a: number, b: number, c: number, d: number, t: number): number {
  const u = 1 - t;
  return u * u * u * a + 3 * u * u * t * b + 3 * u * t * t * c + t * t * t * d;
}

/** Points along a path of the core's: "M", then "L" and "C", absolute. */
export function pointsOf(path: string): Point[] {
  const out: Point[] = [];
  for (const [, command, rest] of path.matchAll(/([MLC])([^MLC]*)/g)) {
    const n = rest!.trim().split(/[\s,]+/).map(Number);
    const from = out.at(-1);
    if (command === "C" && from) {
      for (let i = 1; i <= Look.Steps; i++) {
        const t = i / Look.Steps;
        out.push([bezier(from[0], n[0]!, n[2]!, n[4]!, t), bezier(from[1], n[1]!, n[3]!, n[5]!, t)]);
      }
    } else out.push([n[0]!, n[1]!]);
  }
  return out;
}

export function arrowBox(e: ArrowEdge): Rect {
  const points = pointsOf(e.path);
  if (e.label) {
    const half = measure(e.label, Look.LabelSize, false, false, "sans-serif") / 2;
    const [x, y] = e.labelAt;
    points.push([x - half, y - Look.LabelSize], [x + half, y + Look.LabelSize]);
  }
  const x = Math.min(...points.map((p) => p[0]));
  const y = Math.min(...points.map((p) => p[1]));
  return { x, y, width: Math.max(...points.map((p) => p[0])) - x, height: Math.max(...points.map((p) => p[1])) - y };
}
