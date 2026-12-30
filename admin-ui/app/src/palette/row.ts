import type { IconComponent } from "@/lib/icon";

/* What the palette's window draws, whoever fills it: the box's own search
 * (command-palette.tsx) and the handbook's (handbook/src/search/). Nothing
 * here or in window.tsx, list.tsx, option.tsx, keys.ts and button.tsx asks
 * the box anything, so the handbook can import them as they are. */

/** A line in place of, or under, the rows: still looking, or why not. */
export type Note = { text: string; busy: boolean } | null;

export interface PaletteRow {
  /** Unique across the whole list; also the option's DOM id suffix. */
  id: string;
  group: string;
  title: string;
  /** What the row is, in a tooltip on its title: a repository's description. */
  detail?: string | null;
  /** Beside the title: where a file or a text match is, an issue's state. */
  location?: string;
  /** Under the title: text with what matched marked, as alternating
   *  plain and matched runs. */
  snippet?: readonly string[];
  icon: IconComponent;
  /** The keyboard shortcut that does the same, shown at the right. */
  keys?: readonly string[];
  /** Deletes, or turns something on or off: never the row Enter takes by itself. */
  careful?: boolean;
}

export interface RowGroup<Row extends PaletteRow> {
  id: string;
  /** Its heading, in the reader's language. */
  title: string;
  items: Row[];
  note: Note;
}
