/* The addresses of Notes on the box, as the sidebar and the search link them. */

/** One part of a vault: a note, the notes with a tag, or the graph. */
export type NotesPart = { note: string } | { tag: string } | { view: "graph" } | Record<string, never>;

export function notesAddress(root: string, part: NotesPart = {}): string {
  return `/cloud/notes?${new URLSearchParams({ vault: root, ...part }).toString()}`;
}
