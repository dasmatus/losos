/* The steps of each drag on the canvas, once it has started: panning,
 * drawing a selection rectangle, moving cards (with snapping), resizing
 * one card from any of its eight handles (snapping too, Shift keeps its
 * proportions from a corner) and drawing an arrow. */

import type { Rect, Side } from "../core";
import { ops } from "../ops";
import type { DiagramStore } from "../store";
import { type Guide, Snapper } from "./snapping";

export type Point = { x: number; y: number };
export type Drag =
  | { kind: "pan"; sx: number; sy: number; ox: number; oy: number; moved: boolean }
  | { kind: "marquee"; from: Point; keep: { nodes: string[]; edges: string[] }; moved: boolean }
  | { kind: "move"; ids: string[]; from: Point; box: Rect; done: Point; g: number; moved: boolean; pick: string; snap: Snapper }
  | { kind: "resize"; id: string; handle: string; from: Point; rect: Rect; g: number; snap: Snapper }
  | { kind: "connect"; from: string; side: Side; start: Point; moved: boolean };

export interface Overlay {
  marquee: Rect | null;
  wire: { x1: number; y1: number; x2: number; y2: number } | null;
  guides: Guide[];
}

export function box(rects: readonly Rect[]): Rect {
  const x = Math.min(...rects.map((r) => r.x));
  const y = Math.min(...rects.map((r) => r.y));
  return { x, y, width: Math.max(...rects.map((r) => r.x + r.width)) - x, height: Math.max(...rects.map((r) => r.y + r.height)) - y };
}

function overlaps(a: Rect, b: Rect): boolean {
  return a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y;
}

function inside(a: Rect, b: Rect): boolean {
  return a.x >= b.x && a.y >= b.y && a.x + a.width <= b.x + b.width && a.y + a.height <= b.y + b.height;
}

export class DragSteps {
  constructor(
    private readonly s: DiagramStore,
    private readonly show: (o: Partial<Overlay>) => void,
  ) {}

  /** The cards a move carries: those picked and what lies in picked groups. */
  carried(ids: string[]): Set<string> {
    const nodes = this.s.snap.nodes;
    const groups = nodes.filter((n) => n.type === "group" && ids.includes(n.id));
    return new Set([...ids, ...nodes.filter((n) => groups.some((g) => g.id !== n.id && inside(n, g))).map((n) => n.id)]);
  }

  snapperFor(skip: Set<string>): Snapper {
    return new Snapper(
      this.s.snap.nodes.filter((n) => !skip.has(n.id)),
      this.s.cam.k,
    );
  }

  marquee(d: Extract<Drag, { kind: "marquee" }>, w: Point): void {
    const r = { x: Math.min(d.from.x, w.x), y: Math.min(d.from.y, w.y), width: Math.abs(w.x - d.from.x), height: Math.abs(w.y - d.from.y) };
    if (!d.moved && r.width + r.height < 4 / this.s.cam.k) return;
    d.moved = true;
    this.show({ marquee: r });
    // A group the rectangle lies wholly inside is not picked by it.
    const hit = this.s.snap.nodes.filter((n) => overlaps(n, r) && !(n.type === "group" && inside(r, n)));
    const nodes = [...new Set([...d.keep.nodes, ...hit.map((n) => n.id)])];
    const edges = this.s.snap.edges.filter((e) => nodes.includes(e.fromNode) && nodes.includes(e.toNode)).map((e) => e.id);
    ops().cards.select({ nodes, edges: [...new Set([...d.keep.edges, ...edges])] });
  }

  move(d: Extract<Drag, { kind: "move" }>, w: Point, free: boolean): void {
    let tx = w.x - d.from.x;
    let ty = w.y - d.from.y;
    if (!d.moved && Math.abs(tx) + Math.abs(ty) < 3 / this.s.cam.k) return;
    d.moved = true;
    let guides: Guide[] = [];
    if (!free) {
      const snapped = d.snap.move({ ...d.box, x: d.box.x + tx, y: d.box.y + ty });
      tx += snapped.dx;
      ty += snapped.dy;
      guides = snapped.guides;
    }
    tx = Math.round(tx);
    ty = Math.round(ty);
    this.show({ guides });
    ops().arrange.move(d.ids, tx - d.done.x, ty - d.done.y, d.g);
    d.done = { x: tx, y: ty };
  }

  resize(d: Extract<Drag, { kind: "resize" }>, w: Point, free: boolean, keepRatio: boolean): void {
    const r0 = d.rect;
    const h = d.handle;
    let left = r0.x;
    let top = r0.y;
    let right = r0.x + r0.width;
    let bottom = r0.y + r0.height;
    const guides: Guide[] = [];
    const edge = (value: number, axis: "x" | "y") => {
      if (free) return value;
      const s = d.snap.edge(value, axis, { x: left, y: top, width: right - left, height: bottom - top });
      if (s.guide) guides.push(s.guide);
      return s.value;
    };
    if (h.includes("e")) right = edge(right + w.x - d.from.x, "x");
    if (h.includes("w")) left = edge(left + w.x - d.from.x, "x");
    if (h.includes("s")) bottom = edge(bottom + w.y - d.from.y, "y");
    if (h.includes("n")) top = edge(top + w.y - d.from.y, "y");
    let width = Math.max(40, right - left);
    let height = Math.max(30, bottom - top);
    if (keepRatio && h.length === 2) {
      const k = Math.max(width / r0.width, height / r0.height);
      width = Math.round(r0.width * k);
      height = Math.round(r0.height * k);
    }
    const x = h.includes("w") ? r0.x + r0.width - width : r0.x;
    const y = h.includes("n") ? r0.y + r0.height - height : r0.y;
    this.show({ guides });
    ops().arrange.resize(d.id, { x, y, width, height }, d.g);
  }
}
