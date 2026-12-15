/* Putting numbered figures and what points at them into a document: a
 * numbered figure around the table or code block the cursor is in (or
 * around the selected blocks, or an empty one), a cross-reference to a
 * numbered item, and a list of figures or tables. Each is a plain
 * ProseMirror command, like commands.ts. */

import { wrapIn } from "prosemirror-commands";
import { NodeSelection, type Command, type EditorState } from "prosemirror-state";
import { schema } from "@/mdx/schema";
import { insertBlock } from "./commands";
import { numberingOf, type FigureKind } from "./numbering";

const N = schema.nodes;

/** The table or code block around the cursor, outside any figure. */
function wrappable(state: EditorState): { from: number; to: number } | null {
  const $from = state.selection.$from;
  for (let d = $from.depth; d > 0; d--) {
    const n = $from.node(d);
    if (n.type === N["figure_box"]) return null;
    if (n.type === N["table"] || n.type === N["code_block"]) return { from: $from.before(d), to: $from.after(d) };
  }
  return null;
}

/** A numbered figure with `caption`: around the table or code the cursor
 * is in, else around the selected blocks, else an empty one. */
export function insertFigureBox(caption: string): Command {
  return (state, dispatch, view) => {
    const type = N["figure_box"]!;
    const attrs = { caption, id: "", kind: "" };
    const target = wrappable(state);
    if (target !== null) {
      const range = state.doc.resolve(target.from).blockRange(state.doc.resolve(target.to));
      if (range === null) return false;
      if (dispatch !== undefined) dispatch(state.tr.wrap(range, [{ type, attrs }]).scrollIntoView());
      return true;
    }
    if (!state.selection.empty && wrapIn(type, attrs)(state)) return wrapIn(type, attrs)(state, dispatch, view);
    return insertBlock(type.create(attrs, N["paragraph"]!.create()), true)(state, dispatch, view);
  };
}

/** A cross-reference to the last numbered item before the cursor, or the
 * first one in the document; the bar under the strip changes which. A
 * target with no id of its own is given the one it has now, in the same
 * step, so a figure added above it later cannot take the reference. */
export const insertRef: Command = (state, dispatch) => {
  const list = numberingOf(state.doc);
  const before = list.filter((e) => e.pos < state.selection.from);
  const target = before[before.length - 1] ?? list[0];
  if (dispatch === undefined) return true;
  const tr = state.tr;
  const node = target === undefined ? null : state.doc.nodeAt(target.pos);
  // Only attributes change here, so every position, the selection's too, stays.
  if (node !== null && "id" in node.attrs && node.attrs["id"] === "") tr.setNodeMarkup(target!.pos, undefined, { ...node.attrs, id: target!.id });
  const ref = N["ref"]!.create({ to: target?.id ?? "" });
  tr.replaceSelectionWith(ref);
  const start = tr.selection.from - ref.nodeSize;
  if (start >= 0 && tr.doc.nodeAt(start) === ref) tr.setSelection(NodeSelection.create(tr.doc, start));
  dispatch(tr.scrollIntoView());
  return true;
};

/** A list of every numbered item of one kind. */
export function insertList(kind: FigureKind): Command {
  return insertBlock(N["lof"]!.create({ kind, title: "" }));
}

/** The ids a reference may point at, for the bar's choice. */
export function referable(state: EditorState): string[] {
  return numberingOf(state.doc).map((e) => e.id);
}
