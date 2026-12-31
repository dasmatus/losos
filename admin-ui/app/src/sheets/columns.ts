/* The columns the grid shows: the ones the workbook has, and an empty one in
 * every other place up to Z and a little past the last. An empty one is only
 * here. It has an id of its own already, so the first write to it can name
 * the column it makes (`columnsFor`, sent with the write). */

import type { Field } from "./types";

enum Width {
  /** A to Z. */
  Least = 26,
  /** Empty columns kept after the last one that is written in. */
  Spare = 4,
  /** What the service takes. */
  Most = 256,
}

/** A column as a write names it: 0 is A. */
export interface ColumnPlace {
  id: string;
  position: number;
}

/** A, B, … Z, AA, … as in a spreadsheet's column headers. */
export function columnLetter(index: number): string {
  let out = "";
  for (let n = index; n >= 0; n = Math.floor(n / 26) - 1) out = String.fromCharCode(65 + (n % 26)) + out;
  return out;
}

export function columnIndex(reference: string): number {
  const letters = reference.trim().toUpperCase().replace(/[^A-Z]/g, "");
  let index = 0;
  for (const char of letters) index = index * 26 + char.charCodeAt(0) - 64;
  return index - 1;
}

/** An address such as `Z7`: its column and row, or null. */
export function address(text: string): { column: number; row: number } | null {
  const match = /^([A-Za-z]{1,3})(\d{1,7})$/.exec(text.trim());
  if (match === null) return null;
  const at = { column: columnIndex(match[1]!), row: Number(match[2]) };
  return at.column < Width.Most && at.row > 0 ? at : null;
}

/** The empty columns made so far, and the places of the ones a write may
 *  have to make again after they were emptied. */
const empty = new Map<string, Field>();
const places = new Map<string, number>();

function newId(): string {
  return [...crypto.getRandomValues(new Uint8Array(8))].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

/** The empty column at a place of a sheet, the same one each time. */
export function emptyColumn(sheet: string, position: number): Field {
  const key = `${sheet}:${position}`;
  const known = empty.get(key);
  if (known !== undefined) return known;
  const id = newId();
  // No column of the service starts with "~", so a value written here finds
  // its cell before the box has made the column.
  const made: Field = { id, name: columnLetter(position), kind: "any", position, column: `~${id}` };
  empty.set(key, made);
  places.set(id, position);
  return made;
}

/** Whether the workbook has this column. */
export const isStored = (field: Field): boolean => !field.column.startsWith("~");

/** Whether a column still goes by its letter alone. */
export const isLettered = (field: Field): boolean => field.kind === "any" && field.name === columnLetter(field.position);

/** How many columns to show, at least `least` of them. */
export function widthOf(stored: readonly Field[], least: number): number {
  const last = stored.reduce((max, field) => Math.max(max, field.position), -1);
  return Math.min(Math.max(Width.Least, last + 1 + Width.Spare, least), Width.Most);
}

/** Every column from A on; a column's index is its position. */
export function wholeSheet(sheet: string, stored: readonly Field[], least: number): Field[] {
  const at = new Map(stored.map((field) => [field.position, field]));
  for (const field of stored) if (field.kind === "any") places.set(field.id, field.position);
  return Array.from({ length: widthOf(stored, least) }, (_, position) => at.get(position) ?? emptyColumn(sheet, position));
}

/** The columns a write to `ids` may have to make first. */
export function columnsFor(ids: Iterable<string>): ColumnPlace[] {
  return [...new Set(ids)].flatMap((id) => {
    const position = places.get(id);
    return position === undefined ? [] : [{ id, position }];
  });
}

/** Ids of empty columns that somebody else has made meanwhile, each with the
 *  id the column got. */
export function takenOver(sheet: string, stored: readonly Field[]): Map<string, string> {
  const out = new Map<string, string>();
  for (const field of stored) {
    const mine = empty.get(`${sheet}:${field.position}`)?.id;
    if (mine !== undefined && mine !== field.id) out.set(mine, field.id);
  }
  return out;
}
