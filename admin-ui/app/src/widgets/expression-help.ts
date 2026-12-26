/* Help with the expressions of a widget made from a reading: the names come
 * from backend/code-help-core, and what is written wrong from the reader
 * that runs them (expr.ts). */

import { flawsIn, type Helper, type HelperFlaw } from "@/components/editor/helper";
import { codeLoader } from "@/lib/code-help/language";
import { Expression } from "@/lib/code-help/pkg/losos_code_help_core.js";
import { ExprError, parseExpr } from "./expr";

/** What the reader refuses, on the letter it stopped at. */
function refused(text: string): HelperFlaw[] {
  if (text.trim() === "") return [];
  try {
    parseExpr(text);
    return [];
  } catch (error) {
    if (!(error instanceof ExprError)) throw error;
    const from = Math.min(error.at ?? 0, text.length - 1);
    const to = error.at === null ? text.length : from + 1;
    return [{ from, to, severity: "error", says: error.message, translated: false, holes: {} }];
  }
}

/** Over `reading`; `items` is the list each `it` is one of. */
export function expressionHelp(reading: string, items?: string): Helper {
  const read = (text: string): Expression | null =>
    codeLoader.loaded ? new Expression(text, reading, items) : null;
  return {
    load: () => codeLoader.load(),
    read,
    flaws(text) {
      const wrong = refused(text);
      return wrong.length > 0 ? wrong : flawsIn(read(text));
    },
  };
}

/** Under a number: words, or an expression in one pair of braces. */
export function captionHelp(reading: string): Helper {
  const { load, read, flaws } = expressionHelp(reading);
  // Spaces for the braces, so every place stays where it is.
  const inside = (text: string): string | null =>
    text.startsWith("{") ? ` ${text.slice(1).replace(/\}$/, " ")}` : null;
  return {
    load,
    read(text) {
      const expression = inside(text);
      return expression === null ? null : read(expression);
    },
    flaws(text) {
      const expression = text.endsWith("}") ? inside(text) : null;
      return expression === null ? [] : (flaws?.(expression) ?? []);
    },
  };
}
