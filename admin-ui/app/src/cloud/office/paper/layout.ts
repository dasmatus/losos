/* The document's look on the page, from setup.ts: which blocks make the
 * title page (everything before the first page break, when the look has
 * one), each chapter's number, the headings that start a page and the
 * ones that are centred. All of it is decorations: the file is not
 * touched. The template's own front matter comes in as a transaction's
 * meta (setTemplate), the document's from its front matter node. */

import type { Node as PMNode } from "prosemirror-model";
import { Plugin, PluginKey, type EditorState, type Transaction } from "prosemirror-state";
import { Decoration, DecorationSet } from "prosemirror-view";
import { properties } from "./page";
import { merged, setupOf, type Setup } from "./setup";

/** A heading outside the title page, as the contents list it. */
export interface BodyHeading {
  pos: number;
  /** 1 for a chapter, whatever level the document writes chapters at. */
  depth: number;
  level: number;
  number: string | null;
  text: string;
}

export interface Layout {
  /** The template's front matter, or {} when there is none. */
  base: Record<string, unknown>;
  setup: Setup;
  /** Position just past the title page, or null when there is none. */
  titleEnd: number | null;
  headings: BodyHeading[];
  decorations: DecorationSet;
}

export const layoutKey = new PluginKey<Layout>("paper-layout");

/** A transaction that hands the plugin the template's front matter. */
export function setTemplate(tr: Transaction, base: Record<string, unknown>): Transaction {
  return tr.setMeta(layoutKey, base);
}

export function layoutOf(state: EditorState): Layout | null {
  return layoutKey.getState(state) ?? null;
}

function ownProps(doc: PMNode): Record<string, unknown> {
  const first = doc.firstChild;
  return first?.type.name === "front_matter" ? properties(String(first.attrs["yaml"])) : {};
}

// The title page: the top-level blocks before the first page break.
function titleEndOf(doc: PMNode, setup: Setup): number | null {
  if (!setup.titlePage) return null;
  let end: number | null = null;
  doc.forEach((node, offset) => {
    if (end === null && node.type.name === "page_break") end = offset;
  });
  return end;
}

function headingsOf(doc: PMNode, setup: Setup, titleEnd: number | null): BodyHeading[] {
  const found: { pos: number; level: number; text: string }[] = [];
  doc.descendants((node, pos) => {
    if (node.type.name === "heading" && (titleEnd === null || pos > titleEnd)) {
      found.push({ pos, level: Number(node.attrs["level"]), text: node.textContent });
    }
    return node.isBlock && !node.isTextblock;
  });
  const top = Math.min(...found.map((h) => h.level));
  const counts = [0, 0, 0, 0, 0, 0];
  return found.map((h) => {
    const depth = h.level - top + 1;
    counts[depth - 1]! += 1;
    counts.fill(0, depth);
    const number = setup.headings.numbered ? counts.slice(0, depth).join(".") : null;
    return { ...h, depth, number };
  });
}

function decorate(doc: PMNode, setup: Setup, titleEnd: number | null, headings: BodyHeading[]): DecorationSet {
  const decos: Decoration[] = [];
  if (titleEnd !== null) {
    let first = true;
    doc.forEach((node, offset) => {
      if (offset >= titleEnd || node.type.name === "front_matter") return;
      const cls = `paper-title-block${first ? " is-first" : ""}`;
      first = false;
      decos.push(Decoration.node(offset, offset + node.nodeSize, { class: cls }));
    });
    decos.push(Decoration.node(titleEnd, titleEnd + doc.nodeAt(titleEnd)!.nodeSize, { class: "paper-title-end" }));
  }
  const { center, pageBreakBefore } = setup.headings;
  for (const h of headings) {
    const node = doc.nodeAt(h.pos);
    if (node === null) continue;
    // A heading right after a page break, or first on the page, has its page.
    const before = doc.resolve(h.pos).nodeBefore;
    const fresh = before === null || before.type.name === "page_break" || before.type.name === "front_matter";
    const classes = [
      center >= h.level ? "paper-heading-centred" : "",
      pageBreakBefore >= h.level && !fresh ? "paper-break-before" : "",
    ].filter(Boolean);
    const attrs: Record<string, string> = {};
    if (classes.length > 0) attrs["class"] = classes.join(" ");
    if (h.number !== null) attrs["data-number"] = h.number;
    if (Object.keys(attrs).length > 0) decos.push(Decoration.node(h.pos, h.pos + node.nodeSize, attrs));
  }
  return DecorationSet.create(doc, decos);
}

function build(doc: PMNode, base: Record<string, unknown>): Layout {
  const setup = setupOf(merged(base, ownProps(doc)));
  const titleEnd = titleEndOf(doc, setup);
  const headings = headingsOf(doc, setup, titleEnd);
  return { base, setup, titleEnd, headings, decorations: decorate(doc, setup, titleEnd, headings) };
}

/** The plugin; `base` is what a template gave before the editor opened. */
export function layoutPlugin(base: Record<string, unknown> = {}) {
  return new Plugin<Layout>({
    key: layoutKey,
    state: {
      init: (_, state) => build(state.doc, base),
      apply: (tr, old) => {
        const meta = tr.getMeta(layoutKey) as Record<string, unknown> | undefined;
        if (meta === undefined && !tr.docChanged) return old;
        return build(tr.doc, meta ?? old.base);
      },
    },
    props: { decorations: (state) => layoutKey.getState(state)?.decorations ?? DecorationSet.empty },
  });
}
