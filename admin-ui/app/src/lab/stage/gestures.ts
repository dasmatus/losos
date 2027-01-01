/* What a press on the canvas starts, as in Obsidian's canvas with Figma's
 * hands: an armed tool puts its card down; a handle on a card's side draws
 * an arrow, one at a corner or an edge resizes it; a card is picked and
 * dragged; empty canvas draws a selection rectangle, or pans with the hand,
 * Space, the middle button or a finger. Two fingers zoom (fingers.ts). A
 * double click types into a card or adds one. */

import type { CardNode, Side } from "../core";
import { live } from "../live/session";
import { ops } from "../ops";
import type { DiagramStore } from "../store";
import { box, type Drag, DragSteps, type Overlay, type Point } from "./drags";
import { Fingers } from "./fingers";

export function sidePoint(n: CardNode, side: Side): Point {
  if (side === "top") return { x: n.x + n.width / 2, y: n.y };
  if (side === "bottom") return { x: n.x + n.width / 2, y: n.y + n.height };
  if (side === "left") return { x: n.x, y: n.y + n.height / 2 };
  return { x: n.x + n.width, y: n.y + n.height / 2 };
}

function nearestSide(n: CardNode, w: Point): Side {
  const sides: Side[] = ["top", "right", "bottom", "left"];
  return sides.reduce((a, b) => {
    const pa = sidePoint(n, a);
    const pb = sidePoint(n, b);
    return Math.hypot(pb.x - w.x, pb.y - w.y) < Math.hypot(pa.x - w.x, pa.y - w.y) ? b : a;
  });
}

export class Gestures {
  #drag: Drag | null = null;
  get drag() { return this.#drag; }
  #space = false;
  get space() { return this.#space; }
  set space(value: boolean) { this.#space = value; }
  readonly #fingers = new Fingers();
  /** Whether a finger is on the canvas. */
  get touched() { return this.#fingers.touching; }
  private readonly steps: DragSteps;

  constructor(
    private readonly s: DiagramStore,
    private readonly svg: () => SVGSVGElement | null,
    private readonly show: (o: Partial<Overlay>) => void,
  ) {
    this.steps = new DragSteps(s, show);
  }

  private onStage(ev: { clientX: number; clientY: number }): Point {
    const r = this.svg()!.getBoundingClientRect();
    return { x: ev.clientX - r.left, y: ev.clientY - r.top };
  }

  toCanvas(ev: { clientX: number; clientY: number }): Point {
    const p = this.onStage(ev);
    return this.s.camera.toCanvas(p.x, p.y);
  }

  private stop(): Drag | null {
    const d = this.#drag;
    this.#drag = null;
    this.show({ marquee: null, wire: null, guides: [] });
    return d;
  }

  private start(ev: PointerEvent, drag: Drag): void {
    this.#drag = drag;
    this.svg()?.setPointerCapture(ev.pointerId);
  }

  down(ev: PointerEvent): void {
    // A second finger ends what the first one began.
    if (ev.pointerType === "touch" && this.#fingers.put(ev.pointerId, this.onStage(ev))) {
      this.svg()?.setPointerCapture(ev.pointerId);
      this.stop();
      return;
    }
    const target = ev.target as Element;
    if (target.closest(".dg-editor, a[data-md-link]") || ev.button === 2) return;
    const s = this.s;
    const w = this.toCanvas(ev);
    const cam = s.cam;
    if (ev.button === 1 || this.#space || s.ui.tool === "hand" || (ev.pointerType === "touch" && !target.closest("[data-node],[data-edge]"))) {
      this.start(ev, { kind: "pan", sx: ev.clientX, sy: ev.clientY, ox: cam.x, oy: cam.y, moved: false });
      return;
    }
    if (ev.button !== 0) return;
    const arm = s.ui.arm;
    if (arm) {
      ev.preventDefault();
      if (arm.kind === "template") ops().arrange.template(arm.key, w.x, w.y);
      else ops().cards.add(arm, w.x, w.y);
      return;
    }
    const handle = target.closest("[data-handle]");
    const n = s.node(handle?.getAttribute("data-of") ?? undefined);
    if (handle && n) {
      const side = handle.getAttribute("data-handle") as Side;
      this.start(ev, { kind: "connect", from: n.id, side, start: sidePoint(n, side), moved: false });
      return;
    }
    const grip = target.closest("[data-resize]");
    const g = s.node(grip?.getAttribute("data-of") ?? undefined);
    if (grip && g) {
      const handleName = grip.getAttribute("data-resize") ?? "se";
      this.start(ev, { kind: "resize", id: g.id, handle: handleName, from: w, rect: { ...g }, g: ops().arrange.gesture(), snap: this.steps.snapperFor(new Set([g.id])) });
      return;
    }
    const nodeId = target.closest("[data-node]")?.getAttribute("data-node");
    const node = s.node(nodeId ?? undefined);
    // A group is picked by its frame or label, not its empty inside.
    const hollow = node?.type === "group" && !target.closest("[data-group-label]") && !s.ui.sel.nodes.includes(node.id);
    const edgeId = target.closest("[data-edge]")?.getAttribute("data-edge");
    const add = ev.shiftKey || ev.metaKey || ev.ctrlKey;
    if (node && !hollow) this.pick(ev, node, w, add);
    else if (edgeId) this.pickEdge(edgeId, add);
    else this.start(ev, { kind: "marquee", from: w, keep: add ? s.ui.sel : { nodes: [], edges: [] }, moved: false });
  }

  private pick(ev: PointerEvent, node: CardNode, w: Point, add: boolean): void {
    const sel = this.s.ui.sel;
    let ids = sel.nodes;
    if (add) {
      ids = sel.nodes.includes(node.id) ? sel.nodes.filter((x) => x !== node.id) : [...sel.nodes, node.id];
      ops().cards.select({ nodes: ids, edges: sel.edges });
      if (!ids.includes(node.id)) return;
    } else if (!sel.nodes.includes(node.id)) {
      ids = [node.id];
      ops().cards.select({ nodes: ids, edges: [] });
    }
    const carried = this.steps.carried(ids);
    const moving = this.s.snap.nodes.filter((n) => carried.has(n.id));
    const snap = this.steps.snapperFor(carried);
    this.start(ev, { kind: "move", ids, from: w, box: box(moving), done: { x: 0, y: 0 }, g: ops().arrange.gesture(), moved: false, pick: node.id, snap });
  }

  private pickEdge(id: string, add: boolean): void {
    const sel = this.s.ui.sel;
    if (!add) ops().cards.select({ nodes: [], edges: [id] });
    else ops().cards.select({ nodes: sel.nodes, edges: sel.edges.includes(id) ? sel.edges.filter((x) => x !== id) : [...sel.edges, id] });
  }

  move(ev: PointerEvent): void {
    if (this.#fingers.move(ev.pointerId, this.onStage(ev), this.s.camera)) return;
    const w = this.toCanvas(ev);
    live()?.point(w);
    const d = this.#drag;
    if (!d) return;
    if (d.kind === "pan") {
      const dx = ev.clientX - d.sx;
      const dy = ev.clientY - d.sy;
      if (Math.abs(dx) + Math.abs(dy) > 2) d.moved = true;
      this.s.camera.set({ ...this.s.cam, x: d.ox + dx, y: d.oy + dy });
    } else if (d.kind === "marquee") this.steps.marquee(d, w);
    else if (d.kind === "move") this.steps.move(d, w, ev.altKey);
    else if (d.kind === "resize") this.steps.resize(d, w, ev.altKey, ev.shiftKey);
    else {
      d.moved = true;
      this.show({ wire: { x1: d.start.x, y1: d.start.y, x2: w.x, y2: w.y } });
    }
  }

  up(ev: PointerEvent): void {
    if (this.#fingers.lift(ev.pointerId)) return;
    const d = this.stop();
    if (!d) return;
    if ((d.kind === "pan" && !d.moved && this.s.ui.tool === "select" && !this.#space) || (d.kind === "marquee" && !d.moved && d.keep.nodes.length + d.keep.edges.length === 0)) {
      ops().cards.clear();
    } else if (d.kind === "move" && !d.moved && !ev.shiftKey && this.s.ui.sel.nodes.length > 1) {
      ops().cards.select({ nodes: [d.pick], edges: [] });
    } else if (d.kind === "connect" && d.moved) {
      const w = this.toCanvas(ev);
      const id = document.elementFromPoint(ev.clientX, ev.clientY)?.closest("[data-node]")?.getAttribute("data-node");
      const to = this.s.node(id ?? undefined);
      if (to && to.id !== d.from) ops().cards.connect(d.from, d.side, to.id, nearestSide(to, w));
      else if (!to) ops().cards.connectToNew(d.from, d.side, w.x, w.y);
    }
  }

  double(ev: MouseEvent): void {
    // The press before it captured the pointer, so the event's own target is
    // the whole canvas: ask what is drawn under the pointer instead.
    const target = document.elementFromPoint(ev.clientX, ev.clientY) ?? (ev.target as Element);
    if (target.closest(".dg-editor, a[data-md-link]")) return;
    const w = this.toCanvas(ev);
    const label = target.closest("[data-group-label]")?.getAttribute("data-group-label");
    const nodeId = target.closest("[data-node]")?.getAttribute("data-node");
    const edgeId = target.closest("[data-edge]")?.getAttribute("data-edge");
    const n = this.s.node(nodeId ?? undefined);
    if (label) ops().cards.edit("node", label);
    else if (n && n.type !== "group") ops().cards.edit("node", n.id);
    else if (edgeId) ops().cards.edit("edge", edgeId);
    else ops().cards.add({ kind: "text" }, w.x, w.y);
  }
}
