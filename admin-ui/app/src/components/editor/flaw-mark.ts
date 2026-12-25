import { StateEffect, StateField, type Extension } from "@codemirror/state";
import { Decoration, EditorView, hoverTooltip, type DecorationSet } from "@codemirror/view";
import { describe } from "./describe";

/** A mistake in the text, and what is wrong there. */
export interface EditorFlaw {
  from: number;
  to: number;
  says: string;
}

const setFlaw = StateEffect.define<EditorFlaw | null>();

interface Marked {
  flaw: EditorFlaw | null;
  line: DecorationSet;
}

const marked = StateField.define<Marked>({
  create: () => ({ flaw: null, line: Decoration.none }),
  update(before, change) {
    const news = change.effects.findLast((effect) => effect.is(setFlaw));
    if (news === undefined) return change.docChanged ? { ...before, line: before.line.map(change.changes) } : before;
    const flaw = news.value as EditorFlaw | null;
    const length = change.state.doc.length;
    if (flaw === null || flaw.from >= flaw.to || flaw.to > length) return { flaw: null, line: Decoration.none };
    return { flaw, line: Decoration.set(Decoration.mark({ class: "cm-flaw" }).range(flaw.from, flaw.to)) };
  },
  provide: (field) => EditorView.decorations.from(field, (value) => value.line),
});

/** Draws the mistake under a wavy line and names it under the pointer. */
export function flawMark(): Extension {
  return [
    marked,
    hoverTooltip((view, pos) => {
      const { flaw } = view.state.field(marked);
      if (flaw === null || pos < flaw.from || pos > flaw.to) return null;
      return { pos: flaw.from, end: flaw.to, above: true, create: () => ({ dom: describe([], flaw.says) }) };
    }),
    EditorView.theme({
      ".cm-flaw": { textDecoration: "underline wavy var(--crit) 1px", textUnderlineOffset: "3px" },
    }),
  ];
}

export function showFlaw(view: EditorView, flaw: EditorFlaw | null): void {
  view.dispatch({ effects: setFlaw.of(flaw) });
}
