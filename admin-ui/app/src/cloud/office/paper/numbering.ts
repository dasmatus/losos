/* Numbered figures, tables and listings in the editor's document, counted
 * the way losos-mdx counts them (common's crates/mdx/src/figures/), so the page
 * shows the numbers an export prints: each one with a caption takes the
 * next number of its kind, in reading order. A picture, a chart with a
 * title and a figure around anything else are figures; a captioned table,
 * or a figure around one table, is a table; a figure around one code
 * block is a listing. */

import type { Node as PMNode } from "prosemirror-model";
import { slug } from "./views";

export type FigureKind = "figure" | "table" | "listing";

export interface Numbered {
  kind: FigureKind;
  number: number;
  caption: string;
  /** The id it carries: the author's, made plain, or `figure-3`. */
  id: string;
  pos: number;
}

/** The word before a number, in `en`, `sk` or `de` (English otherwise). */
function wordOf(kind: FigureKind, lang: string): string {
  switch (`${kind}:${lang.slice(0, 2).toLowerCase()}`) {
    case "figure:sk":
      return "Obr.";
    case "figure:de":
      return "Abbildung";
    case "table:sk":
      return "Tabuľka";
    case "table:de":
      return "Tabelle";
    case "listing:sk":
      return "Výpis";
    default:
      return kind === "figure" ? "Figure" : kind === "table" ? "Table" : "Listing";
  }
}

/** `Figure 3`, in the document's language. */
export function labelOf(entry: Numbered, lang: string): string {
  return `${wordOf(entry.kind, lang)} ${entry.number}`;
}

/** What a figure around other blocks is: its own kind, or what is inside. */
export function kindOf(box: PMNode): FigureKind {
  const own = String(box.attrs["kind"] ?? "");
  if (own === "figure" || own === "table" || own === "listing") return own;
  if (box.childCount !== 1) return "figure";
  const only = box.firstChild!.type.name;
  return only === "table" ? "table" : only === "code_block" ? "listing" : "figure";
}

/** The kind, caption and asked-for id of a node that takes a number. */
function numbered(node: PMNode): [FigureKind, string, string] | null {
  const a = node.attrs as Record<string, unknown>;
  const text = (k: string) => (typeof a[k] === "string" ? (a[k] as string) : "");
  let found: [FigureKind, string] | null = null;
  switch (node.type.name) {
    case "figure":
      found = ["figure", text("caption")];
      break;
    case "figure_box":
      found = [kindOf(node), text("caption")];
      break;
    case "table":
      found = ["table", text("caption")];
      break;
    case "chart":
      found = ["figure", text("title")];
      break;
    case "raw": {
      // Kept as written, but losos-mdx still numbers it (mdx/raw-number.ts).
      const kept = a["number"] as readonly [FigureKind, string, string] | null;
      return kept === null ? null : [kept[0], kept[1], kept[2]];
    }
  }
  return found === null || found[1].trim() === "" ? null : [found[0], found[1], text("id")];
}

/** Every numbered item of a document, in reading order. */
export function numberingOf(doc: PMNode): Numbered[] {
  const out: Numbered[] = [];
  const counts: Record<FigureKind, number> = { figure: 0, table: 0, listing: 0 };
  const ids = new Set<string>();
  // Every id an author wrote, so a made-up one never takes it.
  const asked = new Set<string>();
  doc.descendants((node) => {
    const found = numbered(node);
    if (found !== null) asked.add(slug(found[2]));
    return true;
  });
  const unused = (base: string) => {
    let id = base;
    for (let n = 2; ids.has(id) || asked.has(id); n++) id = `${base}-${n}`;
    return id;
  };
  doc.descendants((node, pos) => {
    const found = numbered(node);
    if (found === null) return true;
    const [kind, caption, asked] = found;
    const number = ++counts[kind];
    const wanted = slug(asked);
    const id = wanted !== "" && !ids.has(wanted) ? wanted : unused(`${kind}-${number}`);
    ids.add(id);
    out.push({ kind, number, caption, id, pos });
    return true;
  });
  return out;
}

/** The entry an id names, as `<Ref to>` spells it. */
export function findNumbered(list: Numbered[], to: string): Numbered | null {
  const wanted = slug(to);
  return list.find((e) => e.id === wanted) ?? null;
}
