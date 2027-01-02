import type { Hint } from "@/language-servers/protocol";
import type { Piece } from "../diff/colours";
import type { Row } from "../diff/rows";

/* Puts the names a language server found between the pieces of the rows they
 * belong to. They were found in the new file, so a removed line has none. */

function into(line: readonly Piece[], hints: readonly Hint[]): Piece[] {
  const found: Piece[] = [];
  const left = [...hints].sort((one, other) => one[1] - other[1]);
  const put = (until: number) => {
    while (left[0] !== undefined && left[0][1] <= until) {
      found.push({ text: left.shift()?.[2] ?? "", classes: [], marked: false, hint: true });
    }
  };
  let at = 0;
  for (const piece of line) {
    let { text } = piece;
    // A hint goes in front of what starts at its column.
    for (let next = left[0]; next !== undefined && next[1] < at + text.length; next = left[0]) {
      const before = text.slice(0, next[1] - at);
      if (before !== "") found.push({ ...piece, text: before });
      text = text.slice(before.length);
      at += before.length;
      put(at);
    }
    if (text !== "") found.push({ ...piece, text });
    at += text.length;
  }
  put(at);
  return found;
}

export function withHints(rows: readonly Row[], pieces: readonly (readonly Piece[])[], hints: readonly Hint[]): (readonly Piece[])[] {
  const byLine = new Map<number, Hint[]>();
  for (const hint of hints) byLine.set(hint[0], [...(byLine.get(hint[0]) ?? []), hint]);
  return rows.map((row, place) => {
    const line = pieces[place] ?? [];
    const here = row.new === null ? undefined : byLine.get(row.new);
    return here === undefined ? line : into(line, here);
  });
}
