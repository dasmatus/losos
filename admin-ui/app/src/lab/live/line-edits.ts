/* The edits that make one text into another, line by line. The shared
 * diagram is JSON with one key a line, so two people's changes to
 * different cards touch different lines and merge in the room. */

/** The edits that turn `a` into `b` line by line, as [offset in `a`,
 *  characters to delete, text to insert], the last one first so each can
 *  be applied as it comes. */
export function lineEdits(a: string, b: string): [number, number, string][] {
  if (a === b) return [];
  const split = (s: string) => s.match(/[^\n]*\n|[^\n]+/g) ?? [];
  const A = split(a);
  const B = split(b);
  let p = 0;
  while (p < A.length && p < B.length && A[p] === B[p]) p++;
  let ea = A.length;
  let eb = B.length;
  while (ea > p && eb > p && A[ea - 1] === B[eb - 1]) {
    ea--;
    eb--;
  }
  const at = new Array<number>(A.length + 1);
  at[0] = 0;
  for (let i = 0; i < A.length; i++) at[i + 1] = at[i]! + A[i]!.length;
  const n = ea - p;
  const m = eb - p;
  // Hunks in the middle: [a from, a to, b from, b to], in line numbers.
  const hunks: [number, number, number, number][] = [];
  if (n * m > 4_000_000 || n === 0 || m === 0) {
    hunks.push([p, ea, p, eb]);
  } else {
    // The longest run of lines both keep, by the usual table.
    const w = m + 1;
    const len = new Uint32Array((n + 1) * w);
    for (let i = n - 1; i >= 0; i--) {
      for (let j = m - 1; j >= 0; j--) {
        len[i * w + j] = A[p + i] === B[p + j] ? len[(i + 1) * w + j + 1]! + 1 : Math.max(len[(i + 1) * w + j]!, len[i * w + j + 1]!);
      }
    }
    let i = 0;
    let j = 0;
    let si = 0;
    let sj = 0;
    while (i < n && j < m) {
      if (A[p + i] === B[p + j]) {
        if (si < i || sj < j) hunks.push([p + si, p + i, p + sj, p + j]);
        i++;
        j++;
        si = i;
        sj = j;
      } else if (len[(i + 1) * w + j]! >= len[i * w + j + 1]!) i++;
      else j++;
    }
    if (si < n || sj < m) hunks.push([p + si, p + n, p + sj, p + m]);
  }
  return hunks.reverse().map(([a0, a1, b0, b1]) => [at[a0]!, at[a1]! - at[a0]!, B.slice(b0, b1).join("")]);
}
