import type { CharacterClass, Check, CheckKind, Rule } from "./types";

/* The rule an administrator is writing, as the form's text fields hold it. */

/** The kinds the form offers; the rest need no numbers or words and are
 *  among the ready-made rules. */
export const writtenKinds = [
  "length",
  "count",
  "contains",
  "avoids",
  "digitSum",
  "romanProduct",
  "elementSum",
  "pattern",
] as const satisfies readonly CheckKind[];

export type WrittenKind = (typeof writtenKinds)[number];

export interface RuleDraft {
  kind: WrittenKind;
  of: CharacterClass;
  /** The one number a kind takes: how many, or a total. */
  number: string;
  words: string;
  regex: string;
  label: string;
}

export const emptyDraft: RuleDraft = { kind: "length", of: "digit", number: "", words: "", regex: "", label: "" };

/** What a kind asks for beside itself, and the largest number it takes
 *  (backend/documents-core/src/password_rules/limits.rs). */
export function fieldsOf(kind: WrittenKind): { number: "min" | "times" | "total" | null; most: number; words: boolean } {
  switch (kind) {
    case "length":
    case "count":
      return { number: "min", most: 128, words: false };
    case "contains":
      return { number: "times", most: 128, words: true };
    case "avoids":
      return { number: null, most: 0, words: true };
    case "pattern":
      return { number: null, most: 0, words: false };
    default:
      return { number: "total", most: 9999, words: false };
  }
}

function checkOf(draft: RuleDraft, number: number, any: string[]): Check {
  switch (draft.kind) {
    case "length":
      return { kind: "length", min: number };
    case "count":
      return { kind: "count", of: draft.of, min: number };
    case "contains":
      return { kind: "contains", any, times: number };
    case "avoids":
      return { kind: "avoids", any };
    case "pattern":
      return { kind: "pattern", regex: draft.regex };
    default:
      return { kind: draft.kind, total: number };
  }
}

/** The most words in a rule, and characters in a word (limits.rs). */
enum Most {
  Words = 50,
  Characters = 128,
}

function wordsOf(draft: RuleDraft): string[] {
  return draft.words.split(",").map((word) => word.trim()).filter((word) => word !== "");
}

/** Whether the box takes these words: not too many, none too long. */
export function wordsFit(draft: RuleDraft): boolean {
  const any = wordsOf(draft);
  return any.length <= Most.Words && any.every((word) => [...word].length <= Most.Characters && !/\p{Cc}/u.test(word));
}

/** The rule the form describes, or null while something is missing. */
export function ruleOf(draft: RuleDraft): Rule | null {
  const { number: asked, most, words } = fieldsOf(draft.kind);
  const number = Number(draft.number);
  if (asked !== null && (!Number.isInteger(number) || number < 1 || number > most)) return null;
  const any = wordsOf(draft);
  if (words && (any.length === 0 || !wordsFit(draft))) return null;
  if (draft.kind === "pattern" && draft.regex === "") return null;
  const label = draft.label.trim();
  const check = checkOf(draft, number, any);
  return label === "" ? { check } : { label, check };
}
