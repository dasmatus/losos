import { highlight } from "@/notes/highlight";
import { isSupportedLanguage } from "@/lib/highlighter";
import { pairRows, type Row } from "./rows";
import { changedWords, type Span } from "./words";

/* The colours of a file's rows. A hunk's old text and its new text are each
 * highlighted whole and then cut into lines, so a comment or a string over
 * several lines keeps its colour on every one of them. */

/** Some of a line, the highlighter's classes around it (the outer one
 *  first), and whether the word is one that changed. */
export interface Piece {
  text: string;
  classes: readonly string[];
  marked: boolean;
  /** Words of a language server, which are not in the file. */
  hint?: boolean;
}

function plain(text: string): string {
  return text
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&quot;", '"')
    .replaceAll("&#x27;", "'")
    .replaceAll("&amp;", "&");
}

/** highlight.js's answer (text, and spans with a class) as lines of pieces. */
export function cutLines(html: string): Piece[][] {
  const lines: Piece[][] = [[]];
  const open: string[] = [];
  for (const part of html.split(/(<span class="[^"]*">|<\/span>)/u)) {
    if (part === "</span>") open.pop();
    else if (part.startsWith('<span class="')) open.push(part.slice(13, -2));
    else {
      plain(part)
        .split("\n")
        .forEach((text, i) => {
          if (i > 0) lines.push([]);
          if (text !== "") lines.at(-1)?.push({ text, classes: [...open], marked: false });
        });
    }
  }
  return lines;
}

/** The pieces of a line with the changed words marked, cut where a mark
 *  starts or ends. */
export function mark(line: readonly Piece[], spans: readonly Span[]): Piece[] {
  if (spans.length === 0) return [...line];
  const edges = spans.flat();
  const found: Piece[] = [];
  let at = 0;
  for (const piece of line) {
    const end = at + piece.text.length;
    const cuts = [at, ...edges.filter((edge) => edge > at && edge < end), end];
    for (let i = 0; i + 1 < cuts.length; i += 1) {
      const [from, to] = [cuts[i] ?? at, cuts[i + 1] ?? end];
      const marked = spans.some(([start, stop]) => from >= start && to <= stop);
      found.push({ text: piece.text.slice(from - at, to - at), classes: piece.classes, marked });
    }
    at = end;
  }
  return found;
}

function colouredSide(rows: readonly Row[], places: readonly number[], language: string, into: Piece[][]): void {
  const text = places.map((place) => rows[place]?.text ?? "").join("\n");
  const lines = cutLines(highlight(text, language));
  places.forEach((place, i) => {
    into[place] = lines[i] ?? [];
  });
}

/** Every row's pieces, in the rows' order. */
export function colourRows(rows: readonly Row[], language: string): Piece[][] {
  const pieces: Piece[][] = rows.map(({ text }) => (text === "" ? [] : [{ text, classes: [], marked: false }]));
  if (isSupportedLanguage(language)) {
    let hunk: number[] = [];
    const finish = () => {
      const of = (gone: Row["kind"]) => hunk.filter((place) => rows[place]?.kind !== gone);
      colouredSide(rows, of("add"), language, pieces);
      colouredSide(rows, of("del"), language, pieces);
      hunk = [];
    };
    rows.forEach((row, place) => {
      if (row.kind === "hunk") finish();
      else if (row.kind !== "note") hunk.push(place);
    });
    finish();
  }
  for (const { left, right } of pairRows(rows)) {
    if (left === null || right === null || left === right) continue;
    const [gone, come] = changedWords(rows[left]?.text ?? "", rows[right]?.text ?? "");
    pieces[left] = mark(pieces[left] ?? [], gone);
    pieces[right] = mark(pieces[right] ?? [], come);
  }
  return pieces;
}
