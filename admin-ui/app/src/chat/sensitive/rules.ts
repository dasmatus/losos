/* Keyword and regex lists, EN/DE/SK, matched without case or diacritics on
 * word boundaries; cards and IBANs count as finance, other details personal.
 * Precedence: credentials, legal, health, personal, finance, employment, tax. */

import { findDetails } from "../../lib/sensitive";
import type { Category } from "./detector";
import { PATTERNS } from "./patterns";
import de from "./words-de";
import en from "./words-en";
import sk from "./words-sk";

const WORDS = [en, de, sk];
const LANGS = ["en", "de", "sk"] as const;

export const CATEGORIES: Category[] = [
  "tax",
  "finance",
  "personal",
  "employment",
  "health",
  "credentials",
  "legal",
];

export const PRECEDENCE: Category[] = [
  "credentials",
  "legal",
  "health",
  "personal",
  "finance",
  "employment",
  "tax",
];

export function normalizeText(text: string): string {
  return text
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/\s+/gu, " ")
    .trim();
}

/* ------------------------------------------------------------- matching */

function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** A word boundary that knows letters beyond ASCII. */
enum Boundary {
  Before = "(?<![\\p{L}\\p{N}_])",
  After = "(?![\\p{L}\\p{N}_])",
}

function keywordRegex(kw: string): RegExp | null {
  const n = normalizeText(kw);
  if (n === "") return null;
  const body = escapeRegExp(n).replace(/ /g, "\\s+");
  return new RegExp(`${Boundary.Before}${body}${Boundary.After}`, "iu");
}

function patternRegex(source: string): RegExp | null {
  if (source.trim() === "") return null;
  return new RegExp(`${Boundary.Before}(?:${source})${Boundary.After}`, "iu");
}

const keywordMatchers: Record<Category, RegExp[]> = {} as Record<Category, RegExp[]>;
const patternMatchers: Record<Category, RegExp[]> = {} as Record<Category, RegExp[]>;

for (const category of CATEGORIES) {
  keywordMatchers[category] = WORDS.flatMap((words) => words[category].map(keywordRegex)).filter((r): r is RegExp => r !== null);
  patternMatchers[category] = LANGS.flatMap((lang) => PATTERNS[category][lang].map(patternRegex)).filter((r): r is RegExp => r !== null);
}

function categoryMatches(category: Category, normalized: string): boolean {
  for (const re of keywordMatchers[category]) if (re.test(normalized)) return true;
  for (const re of patternMatchers[category]) if (re.test(normalized)) return true;
  return false;
}

/** The strongest matching category, or null. */
export function ruleMatch(text: string): Category | null {
  if (text.trim() === "") return null;
  const normalized = normalizeText(text);
  const found = new Set<Category>();

  for (const category of CATEGORIES) if (categoryMatches(category, normalized)) found.add(category);

  for (const detail of findDetails(text)) {
    if (detail.kind === "card" || detail.kind === "iban") found.add("finance");
    else found.add("personal");
  }

  for (const category of PRECEDENCE) if (found.has(category)) return category;
  return null;
}
