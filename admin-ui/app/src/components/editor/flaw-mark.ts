import { StateEffect, StateField, type Extension } from "@codemirror/state";
import { Decoration, EditorView, hoverTooltip, type DecorationSet } from "@codemirror/view";
import { describe } from "./describe";

/** A mistake in the text, and what is wrong there. */
export interface EditorFlaw {
  from: number;
  to: number;
  says: string;
  /** An error unless it says otherwise. */
  severity?: "error" | "warning";
}

const setFlaws = StateEffect.define<readonly EditorFlaw[]>();

const line = (flaw: EditorFlaw) =>
  Decoration.mark({ class: `cm-flaw cm-flaw-${flaw.severity ?? "error"}`, says: flaw.says }).range(flaw.from, flaw.to);

const marked = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(before, change) {
    const news = change.effects.findLast((effect) => effect.is(setFlaws));
    if (news === undefined) return before.map(change.changes);
    const flaws = news.value as readonly EditorFlaw[];
    const fits = flaws.filter((flaw) => flaw.from < flaw.to && flaw.to <= change.state.doc.length);
    return Decoration.set(fits.map(line), true);
  },
  provide: (field) => EditorView.decorations.from(field),
});

/** Draws each mistake under a wavy line and names it under the pointer. */
export function flawMark(): Extension {
  return [
    marked,
    hoverTooltip((view, pos) => {
      const here: EditorFlaw[] = [];
      view.state.field(marked).between(pos, pos, (from, to, mark) => {
        here.push({ from, to, says: String(mark.spec.says) });
      });
      const [flaw] = here;
      if (flaw === undefined) return null;
      const says = here.map((one) => one.says).join("\n");
      return { pos: flaw.from, end: flaw.to, above: true, create: () => ({ dom: describe([], says) }) };
    }),
    EditorView.theme({
      ".cm-flaw": { textDecoration: "underline wavy var(--crit) 1px", textUnderlineOffset: "3px" },
      ".cm-flaw-warning": { textDecorationColor: "var(--warn)" },
    }),
  ];
}

export function showFlaws(view: EditorView, flaws: readonly EditorFlaw[]): void {
  view.dispatch({ effects: setFlaws.of(flaws) });
}
