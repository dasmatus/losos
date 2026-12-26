import type { Completion, CompletionContext, CompletionResult, CompletionSource } from "@codemirror/autocomplete";
import type { EditorView } from "@codemirror/view";
import type { Offer } from "@/components/editor/offers";
import { readNote } from "./language";

/* Links and tags while a note or a wiki page is written, and nothing in the
 * rest of its text: backend/code-help-core says where they are and what fits
 * there, and the page tells it which others there are. */

/** What is being written: a link's page, a heading of `heading` (the text
 *  itself when empty), or a tag as far as it goes. */
export interface Spot {
  link?: true;
  heading?: string;
  tag?: string;
}

export interface Known {
  pages?: readonly { path: string; aliases: readonly string[] }[];
  files?: readonly string[];
  tags?: readonly string[];
  /** Pieces of text whose tags count too. */
  texts?: readonly string[];
  /** The text of the page a heading is asked of. */
  target?: string;
}

export interface Beside {
  /** The folder of a wiki page. */
  folder?: string;
  known(spot: Spot): Known | Promise<Known>;
}

/** Writes the link and stops after its brackets, those already there too. */
function link(snippet: string): Completion["apply"] {
  const text = snippet.replace(/\\([\\$}])/g, "$1");
  return (view: EditorView, _shown, from, to) => {
    const closed = view.state.sliceDoc(to, to + 2) === "]]";
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length + (closed ? 2 : 0) },
      userEvent: "input.complete",
      scrollIntoView: true,
    });
  };
}

/** What stands at the right: where a page is, or how deep a heading is. */
function detail({ name, sort, shape }: Offer): string {
  if (sort === "heading") return /^#+/.exec(shape)?.[0] ?? "";
  if (sort === "tag" || shape.replaceAll("-", " ").startsWith(name)) return "";
  const cut = shape.lastIndexOf("/");
  const own = shape.slice(cut + 1);
  return own.startsWith(name) ? shape.slice(0, Math.max(cut, 0)) : own.replace(/\.(note|md)$/i, "");
}

const shown = (offer: Offer): Completion => ({
  label: offer.name,
  type: offer.sort,
  detail: detail(offer),
  apply: offer.sort === "tag" ? offer.name : link(offer.snippet),
});

export function linkWords(beside: Beside): CompletionSource {
  return async (context: CompletionContext): Promise<CompletionResult | null> => {
    // Most of a text has neither before the cursor.
    if (context.matchBefore(/(\[\[|#)[^\n]*/) === null) return null;
    const note = await readNote(context.state.doc.toString(), beside.folder);
    try {
      const spot = note.spot(context.pos);
      if (spot === undefined) return null;
      const place = JSON.parse(spot) as Spot;
      const known = await beside.known(place);
      const found = context.aborted ? undefined : note.offers(context.pos, JSON.stringify(known));
      if (found === undefined) return null;
      const { from, offers } = JSON.parse(found) as { from: number; offers: Offer[] };
      // Tags are asked for again with every letter: a wiki searches for them.
      const kept = place.tag === undefined ? { validFor: /^[^\]|#\n]*$/ } : {};
      return { from, options: offers.map(shown), ...kept };
    } finally {
      note.free();
    }
  };
}
