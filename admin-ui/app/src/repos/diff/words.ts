/* Which words of a changed line changed: the words the old and the new line
 * have in common are found, and the rest is marked. */

/** From one place in a line up to another. */
export type Span = readonly [from: number, to: number];

enum Limit {
  /** Longer lines than this are compared at their two ends only. */
  Words = 240,
  /** A pair with less in common than this share is two different lines. */
  Shared = 0.35,
}

function words(line: string): string[] {
  return line.match(/[\p{L}\p{N}_]+|\s+|[^\p{L}\p{N}_\s]/gu) ?? [];
}

/** Which of `a` and which of `b` are in their longest common run of words. */
function common(a: readonly string[], b: readonly string[]): [boolean[], boolean[]] {
  const inA = a.map(() => false);
  const inB = b.map(() => false);
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) {
    inA[start] = inB[start] = true;
    start += 1;
  }
  let [endA, endB] = [a.length, b.length];
  while (endA > start && endB > start && a[endA - 1] === b[endB - 1]) {
    inA[--endA] = inB[--endB] = true;
  }
  if (endA - start > Limit.Words || endB - start > Limit.Words) return [inA, inB];
  // best[i][j]: how many words the rest of `a` from i and of `b` from j share.
  const best = Array.from({ length: endA - start + 1 }, () => new Uint16Array(endB - start + 1));
  const at = (i: number, j: number) => best[i - start]?.[j - start] ?? 0;
  for (let i = endA - 1; i >= start; i -= 1) {
    for (let j = endB - 1; j >= start; j -= 1) {
      best[i - start]![j - start] = a[i] === b[j] ? at(i + 1, j + 1) + 1 : Math.max(at(i + 1, j), at(i, j + 1));
    }
  }
  for (let i = start, j = start; i < endA && j < endB; ) {
    if (a[i] === b[j]) inA[i++] = inB[j++] = true;
    else if (at(i + 1, j) >= at(i, j + 1)) i += 1;
    else j += 1;
  }
  return [inA, inB];
}

/** The words not in common, those with only spaces between them as one. */
function spans(line: readonly string[], shared: readonly boolean[]): Span[] {
  const found: [number, number][] = [];
  let at = 0;
  let joins = false;
  line.forEach((word, i) => {
    const to = at + word.length;
    const last = found.at(-1);
    if (shared[i] === true) joins = joins && word.trim() === "";
    else {
      if (joins && last !== undefined) last[1] = to;
      else found.push([at, to]);
      joins = true;
    }
    at = to;
  });
  return found;
}

/** What to mark in the old and in the new line. Nothing, when they have so
 *  little in common that every word would be marked. */
export function changedWords(old: string, next: string): [Span[], Span[]] {
  const [a, b] = [words(old), words(next)];
  const [inA, inB] = common(a, b);
  const shared = a.reduce((sum, word, i) => sum + (inA[i] === true ? word.trim().length : 0), 0);
  const longest = Math.max(old.replace(/\s+/gu, "").length, next.replace(/\s+/gu, "").length);
  if (longest === 0 || shared / longest < Limit.Shared) return [[], []];
  return [spans(a, inA), spans(b, inB)];
}
