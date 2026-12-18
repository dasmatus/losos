/* The decision without the model: the strong signals in patterns.ts, EN/DE/SK,
 * plus the identifiers lib/sensitive.ts proves by check digits (cards and
 * IBANs are banking, the rest identity). The first ground in PRECEDENCE wins. */

import { findDetails } from "../../lib/sensitive";
import { CATEGORY_NAMES, type Category } from "./grounds";
import { PATTERNS } from "./patterns";

export const CATEGORIES: readonly Category[] = CATEGORY_NAMES;

export const PRECEDENCE: readonly Category[] = [
  "credentials",
  "identity",
  "banking",
  "health",
  "beliefs",
  "criminal",
  "secrecy",
  "insider",
  "tax",
];

/** Lowercased, diacritics stripped, whitespace folded. */
export function normalizeText(text: string): string {
  return text
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/\s+/gu, " ")
    .trim();
}

/** A word boundary that knows letters beyond ASCII. */
enum Boundary {
  Before = "(?<![\\p{L}\\p{N}_])",
  After = "(?![\\p{L}\\p{N}_])",
}

function patternRegex(source: string): RegExp {
  return new RegExp(`${Boundary.Before}(?:${source})${Boundary.After}`, "iu");
}

const MATCHERS = new Map<Category, RegExp[]>(
  CATEGORIES.map((category) => [category, Object.values(PATTERNS[category]).flat().map(patternRegex)]),
);

/** The ground that `text` touches first in PRECEDENCE, or null. */
export function ruleMatch(text: string): Category | null {
  if (text.trim() === "") return null;
  const normalized = normalizeText(text);
  const found = new Set<Category>();
  for (const [category, matchers] of MATCHERS) {
    if (matchers.some((re) => re.test(normalized))) found.add(category);
  }
  for (const detail of findDetails(text)) {
    found.add(detail.kind === "card" || detail.kind === "iban" ? "banking" : "identity");
  }
  return PRECEDENCE.find((category) => found.has(category)) ?? null;
}
