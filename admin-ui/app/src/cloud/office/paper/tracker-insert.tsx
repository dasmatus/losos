/* Insert › Issue and Insert › Issue board, and Change… on one already in
 * the page: the picker (repos/tracker/embed/picker.tsx) opens in a root of
 * its own, and what is picked goes in as `<Issue id />` or `<Board … />`,
 * or replaces the props of the one being changed. */

import { createRoot } from "react-dom/client";
import { NodeSelection } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { boardChoice, type BoardChoice, type BoardProps } from "@/mdx/tracker-embed";
import { schema } from "@/mdx/schema";
import { Picker, type Picked } from "@/repos/tracker/embed/picker";
import { insertBlock, insertNode } from "./commands";
import { STEP } from "./sync";

interface Ask {
  kind: "issue" | "board";
  /** Where the one being changed is; none for a new one. */
  pos?: number;
}

function startOf(view: EditorView, ask: Ask): BoardChoice {
  const node = ask.pos === undefined ? null : view.state.doc.nodeAt(ask.pos);
  if (node?.type.name === "board") return boardChoice(node.attrs as Partial<BoardProps>);
  return { ...boardChoice({}), q: node?.type.name === "issue" ? String(node.attrs["id"]) : "" };
}

/** Puts what was picked in the page, or in place of the one asked about. */
function place(view: EditorView, ask: Ask, picked: Picked): void {
  const made = picked.kind === "issue" ? schema.nodes["issue"]!.create({ id: picked.id }) : schema.nodes["board"]!.create(picked.props);
  if (ask.pos !== undefined && view.state.doc.nodeAt(ask.pos)?.type === made.type) {
    const tr = view.state.tr.setNodeMarkup(ask.pos, undefined, made.attrs);
    view.dispatch(tr.setSelection(NodeSelection.create(tr.doc, ask.pos)).setMeta(STEP, true));
  } else {
    const cmd = picked.kind === "issue" ? insertNode(made) : insertBlock(made);
    cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
  }
  view.focus();
}

/** Opens the picker for a new issue or board, or for the one at `pos`. */
export function askPick(view: EditorView, ask: Ask): void {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  const close = () =>
    queueMicrotask(() => {
      root.unmount();
      host.remove();
    });
  const pick = (picked: Picked) => {
    close();
    place(view, ask, picked);
  };
  root.render(<Picker kind={ask.kind} start={startOf(view, ask)} onPick={pick} onClose={close} />);
}
