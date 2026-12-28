import {
  snippet,
  startCompletion,
  type Completion,
  type CompletionContext,
  type CompletionResult,
  type CompletionSource,
} from "@codemirror/autocomplete";
import { t, type MessageKey } from "@/lib/i18n";
import { describe } from "./describe";
import { ask, type Helper } from "./helper";

/* The list of suggestions, from what the language says can stand at the
 * cursor. */

/** A suggestion, with the snippet it writes for an editor of another kind. */
export type Suggestion = Completion & { snippet?: string };

export interface Offer {
  name: string;
  sort: string;
  shape: string;
  snippet: string;
  about: string | null;
}

/** The sentence kept under a key; nothing for a name that has none. A
 *  setting is described by the words of its declaration, which have spaces. */
export const meaning = (about: string | null): string =>
  about === null ? "" : /\s/.test(about) ? about : t(about as MessageKey);

/** Writes a snippet, and where it stops in empty quotes, or after what the
 *  language opens its list for, opens the list again: what fits there is
 *  known. The list that offered it closes first. */
function write(text: string, helper: Helper): Completion["apply"] {
  const apply = snippet(text);
  const before = /^[^$]*(?=\$\{1\})/.exec(text)?.[0] ?? "";
  const open = helper.words?.open;
  const names = /"$/.test(before) || (open !== undefined && new RegExp(`(?:${open.source})$`, open.flags).test(before));
  return (view, completion, from, to) => {
    apply(view, completion, from, to);
    if (names) setTimeout(() => startCompletion(view), 0);
  };
}

function completion(offer: Offer, at: number, count: number, helper: Helper): Suggestion {
  const shown: Suggestion = {
    label: offer.name,
    type: offer.sort,
    // The list keeps the language's own order between equal matches.
    boost: Math.round(((count - at) / count) * 20),
    detail: offer.shape.startsWith(offer.name) ? offer.shape.slice(offer.name.length).trim() : offer.shape,
    // A name alone would only say itself again.
    ...(offer.about === null && offer.shape === offer.name ? {} : { info: () => describe(offer.shape, meaning(offer.about)) }),
  };
  return offer.snippet === offer.name ? shown : { ...shown, snippet: offer.snippet, apply: write(offer.snippet, helper) };
}

/** After a space only the props of a tag and the fields of an object are
 *  worth a list nobody asked for. */
const unasked = (typed: string, offers: readonly Offer[]): boolean =>
  /^\s$/.test(typed) && offers.some((offer) => offer.sort !== "property");

/** What can stand at the cursor: as a word is typed, after a dot, a quote or
 *  a `<`, and anywhere on Ctrl+Space. */
export function offerWords(helper: Helper): CompletionSource {
  return async (context: CompletionContext): Promise<CompletionResult | null> => {
    const typed = context.matchBefore(helper.words?.open ?? /[\p{L}_$][\p{L}\d_$]*|--[\w-]*|[.<"'\s]/u);
    if (typed === null && !context.explicit) return null;
    await helper.load();
    const found = ask<{ from: number; offers: Offer[] }>(helper, context.state.doc.toString(), (draft) =>
      draft.offers(context.pos),
    );
    if (found === null || found.offers.length === 0) return null;
    if (!context.explicit && unasked(typed?.text ?? "", found.offers)) return null;
    // A reading or a file has dots in its name, and a colour has dashes.
    const texts = found.offers.every((offer) => ["value", "file", "colour"].includes(offer.sort));
    return {
      from: found.from,
      options: found.offers.map((offer, at) => completion(offer, at, found.offers.length, helper)),
      validFor: helper.words?.more ?? (texts ? /^[\p{L}\d_.-]*$/u : /^[\p{L}\d_$]*$/u),
    };
  };
}
