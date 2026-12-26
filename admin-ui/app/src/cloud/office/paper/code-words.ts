import type { Completion } from "@codemirror/autocomplete";
import type { Suggestion } from "@/components/editor/offers";

/* The suggestions of the code editor as a document uses them: which ones
 * the letters written so far leave, and the text one of them writes. */

export interface Choice {
  shown: Suggestion;
  /** Where the written letters start in the code. */
  from: number;
}

/** What the letters written so far leave, the best ones first. */
export function matching(choices: readonly Choice[], code: string, at: number): Choice[] {
  const rank = ({ shown, from }: Choice): number => {
    const typed = code.slice(from, at).toLowerCase();
    const label = shown.label.toLowerCase();
    if (label.startsWith(typed)) return 0;
    return label.includes(typed) ? 1 : 2;
  };
  const boost = ({ shown }: Choice) => (typeof shown.boost === "number" ? shown.boost : 0);
  return choices
    .map((choice) => ({ choice, rank: rank(choice) }))
    .filter((one) => one.rank < 2)
    .sort((a, b) => a.rank - b.rank || boost(b.choice) - boost(a.choice) || a.choice.shown.label.localeCompare(b.choice.shown.label))
    .map((one) => one.choice);
}

export interface Written {
  text: string;
  /** What is selected afterwards: the first place to fill in. */
  from: number;
  to: number;
}

const plain = (shown: Completion): string => (typeof shown.apply === "string" ? shown.apply : shown.label);

/** The text of a suggestion, its further lines as deep as the first. */
export function written(shown: Suggestion, indent: string): Written {
  if (shown.snippet === undefined) {
    const text = plain(shown);
    return { text, from: text.length, to: text.length };
  }
  let text = "";
  let hole: { order: number; from: number; to: number } | null = null;
  const source = shown.snippet.replaceAll("\n", `\n${indent}`).replaceAll("\t", "  ");
  for (const [piece, escaped, order, word = ""] of source.matchAll(/\\([\\$}])|\$\{(\d+)(?::([^}]*))?\}|[^]/g)) {
    if (order !== undefined) {
      const place = { order: Number(order), from: text.length, to: text.length + word.length };
      if (hole === null || place.order < hole.order) hole = place;
    }
    text += order === undefined ? (escaped ?? piece) : word;
  }
  return { text, from: hole?.from ?? text.length, to: hole?.to ?? text.length };
}
