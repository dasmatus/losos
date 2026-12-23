/* How well a row of the palette matches what was typed. */

import type { Item } from "./items";

/** Lower-case and strip diacritics: "Úložisko" -> "ulozisko". */
export function fold(text: string): string {
  return text
    .toLowerCase()
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "");
}

/* How well an item matches, or null for not at all. Every typed word has to
 * appear somewhere (typing a second word narrows), and then a title that
 * starts with the query beats one with a word that starts with it, which
 * beats one that only contains it, which beats a keyword hit. */
export function score(item: Item, query: string): number | null {
  const q = fold(query.trim());
  if (q.length === 0) return 0;
  const terms = q.split(/\s+/);
  const title = fold(item.title);
  const haystack = `${title} ${fold(item.detail ?? "")} ${fold(item.words ?? "")}`;
  if (!terms.every((term) => haystack.includes(term))) return null;
  if (title.startsWith(q)) return 3;
  if (title.split(/[\s/._-]+/).some((word) => word.startsWith(terms[0] ?? q))) return 2;
  if (title.includes(q)) return 1;
  return 0;
}

/** The items that match, best first; ties keep their order. */
export function rank(items: readonly Item[], query: string): Item[] {
  return items
    .map((item, index) => ({ item, index, score: score(item, query) }))
    .filter((entry): entry is { item: Item; index: number; score: number } => entry.score !== null)
    .sort((a, b) => b.score - a.score || a.index - b.index)
    .map((entry) => entry.item);
}
