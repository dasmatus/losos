/* LosOS Diagrams' model: a JSON Canvas document with its undo history,
 * compiled from admin-ui/lab/core (Rust) to WebAssembly. `bun run lab:core`
 * writes the package into ./core-pkg (gitignored). The contract is
 * admin-ui/lab/core/README.md: strings in, JSON text out, and a refused
 * call answers {"error": code} and changes nothing. */

import init, { DiagramCore } from "./core-pkg/losos_lab_core.js";
import wasmUrl from "./core-pkg/losos_lab_core_bg.wasm?url";

export type Err = { error: string };
export type Side = "top" | "right" | "bottom" | "left";
export type CardKind = "text" | "file" | "link" | "group";
export type Rect = { x: number; y: number; width: number; height: number };

/** A card as the file has it. */
export interface CardNode extends Rect {
  id: string;
  type: CardKind;
  text?: string;
  file?: string;
  url?: string;
  label?: string;
  color?: string;
  styleAttributes?: Record<string, string>;
  losos?: Record<string, unknown>;
}

/** An arrow as the file has it, with the way the core routes it. */
export interface ArrowEdge {
  id: string;
  fromNode: string;
  toNode: string;
  fromSide?: Side;
  toSide?: Side;
  fromEnd?: "none" | "arrow";
  toEnd?: "none" | "arrow";
  color?: string;
  label?: string;
  styleAttributes?: Record<string, string>;
  path: string;
  labelAt: [number, number];
  heads: { x: number; y: number; angle: number; end: "from" | "to" }[];
  sides: [Side, Side];
}

export interface Snap {
  nodes: CardNode[];
  edges: ArrowEdge[];
  canUndo: boolean;
  canRedo: boolean;
  name: string;
}

/** The fields a new card or a change to one may carry; null clears a field. */
export type CardPatch = Partial<Omit<CardNode, "id" | "styleAttributes" | "losos" | "color">> & {
  color?: string | null;
  styleAttributes?: Record<string, string | null>;
  losos?: Record<string, unknown>;
};
export type ArrowPatch = {
  label?: string | null;
  color?: string | null;
  fromEnd?: "none" | "arrow";
  toEnd?: "none" | "arrow";
  styleAttributes?: Record<string, string | null>;
};
export type ArrowSpec = { fromNode: string; toNode: string; fromSide?: Side; toSide?: Side };
export type Picked = { nodes: string[]; edges: string[] };

export function isErr(v: unknown): v is Err {
  return typeof v === "object" && v !== null && "error" in v;
}

export class CoreError extends Error {}

/* Typed calls: each one is the README's signature with the JSON parsed. */
export class Core {
  private constructor(private readonly d: DiagramCore) {}

  static async load(): Promise<Core> {
    await init({ module_or_path: wasmUrl });
    return new Core(new DiagramCore(Date.now()));
  }

  private read<T>(text: string): T | Err {
    try {
      return JSON.parse(text) as T | Err;
    } catch {
      throw new CoreError(`not JSON: ${text.slice(0, 120)}`);
    }
  }

  snapshot(): Snap {
    return this.read<Snap>(this.d.snapshot()) as Snap;
  }
  addCard(spec: CardPatch & { type: CardKind; x: number; y: number }) {
    return this.read<{ node: CardNode }>(this.d.add_card(JSON.stringify(spec)));
  }
  updateCard(id: string, patch: CardPatch) {
    return this.read<{ node: CardNode }>(this.d.update_card(id, JSON.stringify(patch)));
  }
  connect(spec: ArrowSpec) {
    return this.read<{ edge: ArrowEdge }>(this.d.connect(JSON.stringify(spec)));
  }
  updateArrow(id: string, patch: ArrowPatch) {
    return this.read<{ edge: ArrowEdge }>(this.d.update_arrow(id, JSON.stringify(patch)));
  }
  move(ids: string[], dx: number, dy: number, gesture: number) {
    return this.read<{ moved: string[] }>(this.d.move_cards(JSON.stringify(ids), dx, dy, gesture));
  }
  resize(id: string, rect: Rect, gesture: number) {
    const r = { x: Math.round(rect.x), y: Math.round(rect.y), width: Math.round(rect.width), height: Math.round(rect.height) };
    return this.read<{ ok: true }>(this.d.resize(id, JSON.stringify(r), gesture));
  }
  remove(what: Picked) {
    return this.read<Picked>(this.d.delete(JSON.stringify(what)));
  }
  stack(ids: string[], how: "front" | "back") {
    return this.read<{ ok: true }>(this.d.stack(JSON.stringify(ids), how));
  }
  align(ids: string[], how: string) {
    return this.read<{ ok: true }>(this.d.align(JSON.stringify(ids), how));
  }
  group(ids: string[], label: string) {
    return this.read<{ node: CardNode }>(this.d.group(JSON.stringify(ids), label));
  }
  ungroup(ids: string[]) {
    return this.read<{ nodes: string[] }>(this.d.ungroup(JSON.stringify(ids)));
  }
  copy(ids: string[]) {
    return this.read<{ text: string }>(this.d.copy(JSON.stringify(ids)));
  }
  paste(text: string, x: number, y: number) {
    return this.read<Picked & { skipped: number }>(this.d.paste(text, x, y));
  }
  templates(): { key: string }[] {
    return this.read<{ key: string }[]>(this.d.templates()) as { key: string }[];
  }
  insertTemplate(key: string, lang: string, x: number, y: number) {
    return this.read<Picked & { skipped: number }>(this.d.insert_template(key, lang, x, y));
  }
  undo() {
    return this.read<{ ok: true }>(this.d.undo());
  }
  redo() {
    return this.read<{ ok: true }>(this.d.redo());
  }
  startNew(): void {
    this.d.start_new();
  }
  rename(name: string) {
    return this.read<{ name: string }>(this.d.rename(name));
  }
  open(text: string, label: string) {
    return this.read<{ name: string; skipped: number }>(this.d.open(text, label));
  }
  export(): { name: string; filename: string; text: string } {
    return JSON.parse(this.d.export()) as { name: string; filename: string; text: string };
  }
  takeLast(): string | undefined {
    return this.d.take_last();
  }
  peek(text: string) {
    return this.read<{ name: string }>(this.d.peek(text));
  }
  sync(text: string) {
    return this.read<{ skipped: number }>(this.d.sync(text));
  }
}
