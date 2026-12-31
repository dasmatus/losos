/* Choosing, adding and changing cards and arrows. Each is one core call,
 * then a re-read, so one undo takes it back. */

import { isPackedCanvas } from "@/lib/canvas-files";
import { t } from "@/lib/i18n";
import { isPicture, putInside } from "../canvas/pack";
import type { ArrowPatch, CardKind, CardNode, CardPatch, Picked, Side } from "../core";
import { deviceKinds } from "../devices";
import { live } from "../live/session";
import { type Arm, type DiagramStore, nothingPicked } from "../store";
import { answer } from "./answer";

type Size = [number, number];

/** The size a new card of each kind starts at. */
function sizeOf(arm: Arm["kind"]): Size {
  const sizes: Record<Arm["kind"], Size> = {
    text: [250, 60],
    note: [220, 160],
    shape: [180, 100],
    group: [400, 300],
    link: [300, 90],
    file: [260, 80],
    device: [176, 72],
    machine: [220, 110],
    template: [0, 0],
  };
  return sizes[arm];
}

export class CardOps {
  constructor(private readonly s: DiagramStore) {}

  select(sel: Picked): void {
    const s = this.s;
    const e = s.ui.editing;
    const editing = e && !sel.nodes.includes(e.id) && !sel.edges.includes(e.id) ? null : e;
    s.setUi({ sel, editing });
  }

  selectAll(): void {
    this.select({ nodes: this.s.snap.nodes.map((n) => n.id), edges: this.s.snap.edges.map((e) => e.id) });
  }

  clear(): void {
    this.s.setUi({ sel: nothingPicked(), editing: null, arm: null });
  }

  arm(arm: Arm | null): void {
    this.s.setUi({ arm, tool: "select", editing: null });
  }

  tool(tool: "select" | "hand"): void {
    this.s.setUi({ tool, arm: null });
  }

  edit(kind: "node" | "edge", id: string): void {
    const n = kind === "node" ? this.s.node(id) : undefined;
    if (kind === "node" && (!n || n.type === "file")) return;
    this.s.setUi({ editing: { kind, id } });
  }

  stopEditing(): void {
    if (this.s.ui.editing) this.s.setUi({ editing: null });
  }

  /** Puts down a card for the file `path` in LosOS Cloud. While a packed
   *  diagram is edited live its text alone is written back, so a picture
   *  goes into the file here; any other save takes it along. */
  async place(path: string, x: number, y: number): Promise<void> {
    const s = this.s;
    const open = s.cloudFile;
    let file = path;
    if (live() && open?.id !== undefined && isPackedCanvas(open.path) && isPicture(path)) {
      try {
        file = await putInside(open.id, path);
      } catch {
        s.toast(t("dg.toast.pictureLinked"));
      }
      if (s.cloudFile?.id !== open.id) return;
    }
    this.add({ kind: "file", file }, x, y);
  }

  /** The card an armed tool makes, centred on x, y. */
  private specOf(arm: Exclude<Arm, { kind: "template" }>, x: number, y: number): CardPatch & { type: CardKind; x: number; y: number } {
    const [w, h] = sizeOf(arm.kind);
    const at = { x: Math.round(x - w / 2), y: Math.round(y - h / 2), width: w, height: h };
    switch (arm.kind) {
      case "text":
        return { type: "text", ...at, text: "" };
      case "note":
        return { type: "text", ...at, text: "", color: "3", styleAttributes: { shape: "note" } };
      case "shape":
        return { type: "text", ...at, text: "", ...(arm.shape ? { styleAttributes: { shape: arm.shape } } : {}) };
      case "group":
        return { type: "group", ...at, label: t("dg.card.groupLabel") };
      case "link":
        return { type: "link", ...at, url: "https://" };
      case "file":
        return { type: "file", ...at, file: arm.file };
      case "device":
      {
        const kind = deviceKinds().find((k) => k.key === arm.device);
        return { type: "text", ...at, text: kind ? t(kind.name) : "", losos: { device: { type: arm.device } } };
      }
      case "machine": {
        const name = arm.name ?? t("dg.machine.newName");
        const machine = { name, ...(arm.image ? { image: arm.image } : {}), ...(arm.order ? { order: arm.order } : {}) };
        return { type: "text", ...at, color: "5", text: `**${name}**\n${arm.imageName ?? ""}`.trim(), losos: { machine } };
      }
    }
  }

  /** Puts down what is armed (or a text card) centred on x, y. */
  add(arm: Exclude<Arm, { kind: "template" }>, x: number, y: number, extra: CardPatch = {}): CardNode | null {
    const s = this.s;
    const r = answer(s, s.core.addCard({ ...this.specOf(arm, x, y), ...extra }));
    s.ui = { ...s.ui, arm: null };
    s.refresh();
    if (!r) return null;
    this.select({ nodes: [r.node.id], edges: [] });
    const typed = Object.keys(extra).length > 0;
    if (!typed && arm.kind !== "machine" && arm.kind !== "file" && arm.kind !== "group") this.edit("node", r.node.id);
    return r.node;
  }

  update(id: string, patch: CardPatch): void {
    const s = this.s;
    answer(s, s.core.updateCard(id, patch));
    s.refresh();
  }

  /** The same change to every card and arrow picked. */
  restyle(sel: Picked, card: CardPatch, arrow: ArrowPatch): void {
    const s = this.s;
    for (const id of sel.nodes) answer(s, s.core.updateCard(id, card));
    for (const id of sel.edges) answer(s, s.core.updateArrow(id, arrow));
    s.refresh();
  }

  updateArrow(id: string, patch: ArrowPatch): void {
    const s = this.s;
    answer(s, s.core.updateArrow(id, patch));
    s.refresh();
  }

  connect(from: string, fromSide: Side, to: string, toSide: Side): void {
    const s = this.s;
    if (from === to) return;
    const r = answer(s, s.core.connect({ fromNode: from, toNode: to, fromSide, toSide }));
    s.refresh();
    if (r) this.select({ nodes: [], edges: [r.edge.id] });
  }

  /** An arrow dropped on empty canvas: a new card there, joined to it. */
  connectToNew(from: string, fromSide: Side, x: number, y: number): void {
    const s = this.s;
    const card = answer(s, s.core.addCard(this.specOf({ kind: "text" }, x, y)));
    if (!card) return;
    answer(s, s.core.connect({ fromNode: from, toNode: card.node.id, fromSide }));
    s.refresh();
    this.select({ nodes: [card.node.id], edges: [] });
    this.edit("node", card.node.id);
  }
}
