import { Prec, StateEffect, StateField, type Extension, type Transaction } from "@codemirror/state";
import { EditorView, hoverTooltip, keymap, showTooltip, type Tooltip } from "@codemirror/view";
import { describe } from "./describe";
import { ask, type Helper } from "./helper";
import { meaning } from "./offers";

/* What a word is, under the pointer, and what a call takes, while its
 * arguments are written. */

interface Hover {
  from: number;
  to: number;
  shape: string;
  about: string | null;
}

interface Call {
  at: number;
  name: string;
  takes: string[];
  gives: string;
  argument: number;
  about: string | null;
}

/** The meaning of the word under the pointer. */
export function wordHover(helper: Helper): Extension {
  return hoverTooltip((view, pos) => {
    const found = ask<Hover>(helper, view.state.doc.toString(), (draft) => draft.hover(pos));
    if (found === null) return null;
    return {
      pos: found.from,
      end: found.to,
      above: true,
      create: () => ({ dom: describe(found.shape, meaning(found.about)) }),
    };
  });
}

const close = StateEffect.define<null>();

/** Read from the change itself: its state is not there yet in an update. */
function hint(helper: Helper, { newDoc, newSelection: { main } }: Transaction): Tooltip | null {
  if (!main.empty) return null;
  const call = ask<Call>(helper, newDoc.toString(), (draft) => draft.call(main.head));
  if (call === null) return null;
  const takes = call.takes.flatMap((one, at) => (at === 0 ? [one] : [", ", one]));
  const parts = [`${call.name}(`, ...takes, `) -> ${call.gives}`];
  return {
    pos: call.at,
    above: true,
    strictSide: true,
    create: () => {
      const dom = describe(parts, meaning(call.about), 1 + call.argument * 2);
      // Over the first line it lies on what is above the editor.
      dom.style.pointerEvents = "none";
      return { dom };
    },
  };
}

/** What a call takes, from its first bracket until the cursor leaves it. */
export function callHint(helper: Helper): Extension {
  const shownHint = StateField.define<Tooltip | null>({
    create: () => null,
    update(shown, change) {
      if (change.effects.some((effect) => effect.is(close))) return null;
      if (change.docChanged && change.isUserEvent("input")) return hint(helper, change);
      if (shown === null || !(change.docChanged || change.selection)) return shown;
      return hint(helper, change);
    },
    provide: (field) => showTooltip.from(field),
  });
  const hide = (view: EditorView) => {
    if (view.state.field(shownHint) === null) return false;
    view.dispatch({ effects: close.of(null) });
    return true;
  };
  return [
    shownHint,
    EditorView.domEventHandlers({ blur: (_event, view) => void hide(view) }),
    // After the list of suggestions, which Escape closes first.
    Prec.low(keymap.of([{ key: "Escape", run: hide }])),
  ];
}
