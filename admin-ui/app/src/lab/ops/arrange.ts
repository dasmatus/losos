/* Moving, sizing, grouping, lining up, stacking, removing, copying and
 * pasting cards, templates, and undo. A drag is many steps under one
 * gesture number, which the core keeps as one undo step. */

import { getLocale } from "@/lib/i18n";
import { t } from "@/lib/i18n";
import { isErr, type Picked, type Rect } from "../core";
import { live } from "../live/session";
import type { DiagramStore } from "../store";
import { answer } from "./answer";
import type { CardOps } from "./cards";

export class ArrangeOps {
  private gestures = 0;

  constructor(
    private readonly s: DiagramStore,
    private readonly cards: CardOps,
  ) {}

  /** A number for one drag; every step of it is one undo step together. */
  gesture(): number {
    this.gestures += 1;
    return this.gestures;
  }

  move(ids: string[], dx: number, dy: number, gesture: number): void {
    const s = this.s;
    if ((!dx && !dy) || ids.length === 0) return;
    answer(s, s.core.move(ids, dx, dy, gesture));
    s.refresh();
  }

  resize(id: string, rect: Rect, gesture: number): void {
    const s = this.s;
    answer(s, s.core.resize(id, rect, gesture));
    s.refresh();
  }

  remove(sel: Picked = this.s.ui.sel): void {
    const s = this.s;
    if (sel.nodes.length === 0 && sel.edges.length === 0) return;
    answer(s, s.core.remove(sel));
    s.refresh();
    this.cards.clear();
  }

  group(ids: string[]): void {
    const s = this.s;
    const r = answer(s, s.core.group(ids, t("dg.card.groupLabel")));
    s.refresh();
    if (r) this.cards.select({ nodes: [r.node.id], edges: [] });
  }

  ungroup(ids: string[]): void {
    const s = this.s;
    const r = answer(s, s.core.ungroup(ids));
    s.refresh();
    if (r) this.cards.select({ nodes: r.nodes, edges: [] });
  }

  stack(ids: string[], how: "front" | "back"): void {
    const s = this.s;
    answer(s, s.core.stack(ids, how));
    s.refresh();
  }

  align(ids: string[], how: string): void {
    const s = this.s;
    answer(s, s.core.align(ids, how));
    s.refresh();
  }

  copy(ids: string[]): string | null {
    if (ids.length === 0) return null;
    const r = this.s.core.copy(ids);
    return isErr(r) ? null : r.text;
  }

  /** A canvas fragment centred on x, y; an address becomes a link card,
   *  other text a text card. */
  paste(text: string, x: number, y: number): void {
    const s = this.s;
    const trimmed = text.trim();
    if (!trimmed) return;
    if (trimmed.startsWith("{")) {
      const r = s.core.paste(trimmed, Math.round(x), Math.round(y));
      if (!isErr(r)) {
        s.refresh();
        this.cards.select({ nodes: r.nodes, edges: r.edges });
        if (r.skipped) s.toast(t("dg.toast.pasteSkipped", { count: r.skipped }));
        return;
      }
    }
    if (/^https?:\/\/\S+$/.test(trimmed)) this.cards.add({ kind: "link" }, x, y, { url: trimmed });
    else this.cards.add({ kind: "text" }, x, y, { text: trimmed.slice(0, 20000) });
  }

  duplicate(sel: Picked = this.s.ui.sel): void {
    const text = this.copy(sel.nodes);
    if (!text) return;
    const ns = this.s.snap.nodes.filter((n) => sel.nodes.includes(n.id));
    const cx = (Math.min(...ns.map((n) => n.x)) + Math.max(...ns.map((n) => n.x + n.width))) / 2;
    const cy = (Math.min(...ns.map((n) => n.y)) + Math.max(...ns.map((n) => n.y + n.height))) / 2;
    this.paste(text, cx + 40, cy + 40);
  }

  template(key: string, x: number, y: number): void {
    const s = this.s;
    const r = answer(s, s.core.insertTemplate(key, getLocale(), Math.round(x), Math.round(y)));
    s.ui = { ...s.ui, arm: null };
    s.refresh();
    if (r) this.cards.select({ nodes: r.nodes, edges: r.edges });
  }

  /** Back one step: the room's own history while editing together. */
  undo(): void {
    const room = live();
    if (room) room.undoStep();
    else if (!isErr(this.s.core.undo())) this.s.refresh();
    this.cards.stopEditing();
  }

  redo(): void {
    const room = live();
    if (room) room.redoStep();
    else if (!isErr(this.s.core.redo())) this.s.refresh();
    this.cards.stopEditing();
  }
}
