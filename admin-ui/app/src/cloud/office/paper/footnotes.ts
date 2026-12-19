/* Footnotes on the page while a document is edited, numbered the way
 * losos-mdx numbers them (backend/mdx/src/render/footnotes.rs), so the page
 * shows the numbers the PDF prints: every citation is a note of its own,
 * numbered through the document in reading order, and a source cited twice
 * is two notes with the same text. A citation inside a note, or of a note
 * nobody wrote, takes no number. Each note's text lists the numbers that
 * cite it. The numbers are decorations (`data-number`, `data-numbers`),
 * drawn by paper.css; the document keeps the labels the author wrote. */

import type { Node as PMNode } from "prosemirror-model";
import { Plugin, PluginKey, type EditorState } from "prosemirror-state";
import { Decoration, DecorationSet } from "prosemirror-view";

/** A note's label as losos-mdx matches it. */
function key(node: PMNode): string {
  return String(node.attrs["label"]).toLowerCase();
}

/** Each citation's number, by its position, and each note's numbers, by
 * its label, in reading order. */
export function footnoteNumbers(doc: PMNode): { calls: Map<number, number>; notes: Map<string, number[]> } {
  const defined = new Set<string>();
  doc.descendants((node) => {
    if (node.type.name === "footnote_definition") defined.add(key(node));
    return true;
  });
  const calls = new Map<number, number>();
  const notes = new Map<string, number[]>();
  doc.descendants((node, pos) => {
    if (node.type.name === "footnote_definition") return false;
    if (node.type.name !== "footnote_ref" || !defined.has(key(node))) return true;
    const n = calls.size + 1;
    calls.set(pos, n);
    notes.set(key(node), [...(notes.get(key(node)) ?? []), n]);
    return false;
  });
  return { calls, notes };
}

function decorate(state: EditorState): DecorationSet {
  const { calls, notes } = footnoteNumbers(state.doc);
  const out: Decoration[] = [];
  for (const [pos, n] of calls) {
    const node = state.doc.nodeAt(pos);
    if (node !== null) out.push(Decoration.node(pos, pos + node.nodeSize, { "data-number": String(n) }));
  }
  state.doc.descendants((node, pos) => {
    if (node.type.name !== "footnote_definition") return true;
    const numbers = notes.get(key(node));
    if (numbers !== undefined) out.push(Decoration.node(pos, pos + node.nodeSize, { "data-numbers": `${numbers.join(", ")}.` }));
    return false;
  });
  return DecorationSet.create(state.doc, out);
}

export function footnotesPlugin() {
  const pluginKey = new PluginKey<DecorationSet>("paper-footnotes");
  return new Plugin<DecorationSet>({
    key: pluginKey,
    state: {
      init: (_, state) => decorate(state),
      apply: (tr, old, _prev, state) => (tr.docChanged ? decorate(state) : old),
    },
    props: { decorations: (state) => pluginKey.getState(state) },
  });
}
