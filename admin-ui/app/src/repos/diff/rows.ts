import type { Side } from "../api";

/* A file's patch as rows with both line numbers, its hunks, and the pairs
 * of lines the split view sets side by side. */

export type RowKind = "hunk" | "add" | "del" | "ctx" | "note";

export interface Row {
  kind: RowKind;
  old: number | null;
  new: number | null;
  text: string;
}

/** The rows of one file's patch, numbered. */
export function parsePatch(patch: string): Row[] {
  const rows: Row[] = [];
  let o = 0;
  let n = 0;
  for (const line of patch.split("\n")) {
    if (line.startsWith("@@")) {
      const m = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@(.*)$/u.exec(line);
      o = Number(m?.[1] ?? 0);
      n = Number(m?.[2] ?? 0);
      rows.push({ kind: "hunk", old: null, new: null, text: line });
      continue;
    }
    const mark = line[0];
    const text = line.slice(1);
    if (mark === "+") rows.push({ kind: "add", old: null, new: n++, text });
    else if (mark === "-") rows.push({ kind: "del", old: o++, new: null, text });
    else if (mark === "\\") rows.push({ kind: "note", old: null, new: null, text: line });
    else if (mark === " ") rows.push({ kind: "ctx", old: o++, new: n++, text });
  }
  return rows;
}

/** Where a comment on this row lands: removed lines on the old side. */
export function anchor(row: Row): { side: Side; line: number } | null {
  if (row.kind === "del" && row.old !== null) return { side: "old", line: row.old };
  if ((row.kind === "add" || row.kind === "ctx") && row.new !== null) return { side: "new", line: row.new };
  return null;
}

/** An anchor as one word, to compare and to look up by. */
export function anchorKey(at: { side: Side; line: number }): string {
  return `${at.side}:${at.line}`;
}

/** Two rows beside each other, by their places in the file's rows. A row
 *  across both sides (a hunk's header, a note) is on the left alone. */
export interface Pair {
  left: number | null;
  right: number | null;
}

/** The rows as the split view shows them: a run of removed lines beside
 *  the run of added ones that follows it, line by line. */
export function pairRows(rows: readonly Row[]): Pair[] {
  const pairs: Pair[] = [];
  let at = 0;
  const notes: number[] = [];
  // A note that the file has no last newline may follow each of the runs.
  const run = (kind: RowKind): number[] => {
    const found: number[] = [];
    for (; rows[at]?.kind === kind; at += 1) found.push(at);
    if (found.length > 0 && rows[at]?.kind === "note") notes.push(at++);
    return found;
  };
  while (at < rows.length) {
    const kind = rows[at]?.kind;
    if (kind === "del" || kind === "add") {
      const gone = run("del");
      const come = run("add");
      for (let i = 0; i < Math.max(gone.length, come.length); i += 1) {
        pairs.push({ left: gone[i] ?? null, right: come[i] ?? null });
      }
      for (const left of notes.splice(0)) pairs.push({ left, right: null });
    } else {
      pairs.push({ left: at, right: kind === "ctx" ? at : null });
      at += 1;
    }
  }
  return pairs;
}
