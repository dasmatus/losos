/* Insert › Issue and Insert › Issue board, and Change… on one already in
 * the page: the picker (repos/tracker/embed/picker.tsx) opens, and what is
 * picked goes in as `<Issue id />` or `<Board … />`, or replaces the props
 * of the one being changed. The bar and the fields strip ask for it with
 * an event on the editor, so neither needs the other. */

import * as React from "react";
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

export enum PickEvent {
  Name = "paper-tracker-pick",
}

/** Asks the page's picker to open. */
export function askPick(view: EditorView, ask: Ask): void {
  view.dom.dispatchEvent(new CustomEvent<Ask>(PickEvent.Name, { detail: ask }));
}

function startOf(view: EditorView, ask: Ask): BoardChoice {
  const node = ask.pos === undefined ? null : view.state.doc.nodeAt(ask.pos);
  if (node?.type.name === "board") return boardChoice(node.attrs as Partial<BoardProps>);
  return { ...boardChoice({}), q: node?.type.name === "issue" ? String(node.attrs["id"]) : "" };
}

export function TrackerInsert({ view }: { view: EditorView | null }) {
  const [ask, setAsk] = React.useState<Ask | null>(null);
  React.useEffect(() => {
    if (view === null) return;
    const on = (e: Event) => setAsk((e as CustomEvent<Ask>).detail);
    view.dom.addEventListener(PickEvent.Name, on);
    return () => view.dom.removeEventListener(PickEvent.Name, on);
  }, [view]);
  if (view === null || ask === null) return null;

  const pick = (p: Picked) => {
    const made = p.kind === "issue" ? schema.nodes["issue"]!.create({ id: p.id }) : schema.nodes["board"]!.create(p.props);
    setAsk(null);
    if (ask.pos !== undefined && view.state.doc.nodeAt(ask.pos)?.type === made.type) {
      const tr = view.state.tr.setNodeMarkup(ask.pos, undefined, made.attrs);
      view.dispatch(tr.setSelection(NodeSelection.create(tr.doc, ask.pos)).setMeta(STEP, true));
    } else {
      const cmd = p.kind === "issue" ? insertNode(made) : insertBlock(made);
      cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    }
    view.focus();
  };
  return <Picker kind={ask.kind} start={startOf(view, ask)} onPick={pick} onClose={() => setAsk(null)} />;
}
