import {
  snippetCompletion,
  type Completion,
  type CompletionContext,
  type CompletionResult,
} from "@codemirror/autocomplete";
import { Prec, StateEffect, StateField, type Extension, type Transaction } from "@codemirror/state";
import { hoverTooltip, keymap, showTooltip, type Tooltip } from "@codemirror/view";
import { describe } from "@/components/editor/describe";
import { t, type MessageKey } from "@/lib/i18n";
import { askDraft, loadLanguage } from "./language";

/* Help while an administrator writes password rules. What fits, what a word
 * is and what a call wants come from the language itself
 * (backend/password-rules-core/src/assist), which `losos lsp` asks too. */

interface Offer {
  name: string;
  sort: "keyword" | "constant" | "variable" | "method" | "function" | "value";
  shape: string;
  snippet: string;
  word: string | null;
}

interface Hover {
  from: number;
  to: number;
  shape: string;
  word: string | null;
}

interface Call {
  at: number;
  name: string;
  takes: string[];
  gives: string;
  argument: number;
}

const meaning = (word: string | null): string => (word === null ? "" : t(`passwordRules.word.${word}` as MessageKey));

function completion(offer: Offer, at: number, count: number): Completion {
  const shown: Completion = {
    label: offer.name,
    type: offer.sort,
    // The list keeps the language's own order between equal matches.
    boost: Math.round(((count - at) / count) * 20),
    detail: offer.shape.slice(offer.name.length).trim(),
    info: () => describe(offer.shape, meaning(offer.word)),
  };
  return offer.snippet === offer.name ? shown : snippetCompletion(offer.snippet, shown);
}

/** What can stand at the cursor: as a word is typed, after a dot, and
 *  anywhere on Ctrl+Space. */
export async function offerWords(context: CompletionContext): Promise<CompletionResult | null> {
  const before = context.matchBefore(/[\p{L}_][\p{L}\d_]*|\./u);
  if (before === null && !context.explicit) return null;
  await loadLanguage();
  const script = context.state.doc.toString();
  const found = askDraft<{ from: number; offers: Offer[] }>(script, (draft) => draft.offers(context.pos));
  if (found === null || found.offers.length === 0) return null;
  return {
    from: found.from,
    options: found.offers.map((offer, at) => completion(offer, at, found.offers.length)),
    validFor: /^[\p{L}\d_]*$/u,
  };
}

/** The meaning of the word under the pointer. */
export function wordHover(): Extension {
  return hoverTooltip((view, pos) => {
    const found = askDraft<Hover>(view.state.doc.toString(), (draft) => draft.hover(pos));
    if (found === null) return null;
    return {
      pos: found.from,
      end: found.to,
      above: true,
      create: () => ({ dom: describe(found.shape, meaning(found.word)) }),
    };
  });
}

const close = StateEffect.define<null>();

/** Read from the change itself: its state is not there yet in an update. */
function hint({ newDoc, newSelection: { main } }: Transaction): Tooltip | null {
  if (!main.empty) return null;
  const call = askDraft<Call>(newDoc.toString(), (draft) => draft.call(main.head));
  if (call === null) return null;
  const parts = [`${call.name}(`, ...call.takes.flatMap((takes, at) => (at === 0 ? [takes] : [", ", takes])), `) -> ${call.gives}`];
  return {
    pos: call.at,
    above: true,
    strictSide: true,
    create: () => ({ dom: describe(parts, meaning(call.name), 1 + call.argument * 2) }),
  };
}

const shownHint = StateField.define<Tooltip | null>({
  create: () => null,
  update(shown, change) {
    if (change.effects.some((effect) => effect.is(close))) return null;
    if (change.docChanged && change.isUserEvent("input")) return hint(change);
    if (shown === null || !(change.docChanged || change.selection)) return shown;
    return hint(change);
  },
  provide: (field) => showTooltip.from(field),
});

/** What a call takes, from its first bracket until the cursor leaves it. */
export function callHint(): Extension {
  return [
    shownHint,
    // After the list of suggestions, which Escape closes first.
    Prec.low(
      keymap.of([
        {
          key: "Escape",
          run: (view) => {
            if (view.state.field(shownHint) === null) return false;
            view.dispatch({ effects: close.of(null) });
            return true;
          },
        },
      ]),
    ),
  ];
}
