/* Made by scripts/graph.ts from backend/graphql-cloud/note-types.graphql: change that. */

export interface Vault {
  /** The folder, from the person's home; empty on a knowledge base. */
  root: string;
  name: string;
  folderId: number;
  notes: Note[];
  /** JSON Canvas files, with the links their cards make. */
  canvases: Note[];
  files: Attachment[];
  folders: string[];
}

export interface Note {
  id: number;
  /** From the vault's folder. */
  path: string;
  /** Bytes. */
  size: number;
  /** Unix seconds. */
  mtime: number;
  etag: string;
  /** The `title` property, if it has one. */
  title: string | null;
  aliases: string[];
  /** Without the `#`. */
  tags: string[];
  links: NoteLink[];
  /** Never shown on a knowledge base. */
  private: boolean;
}

export interface NoteLink {
  target: string;
  /** Shown inside the note instead of linked. */
  embed: boolean;
}

export interface Attachment {
  id: number;
  path: string;
  mime: string;
  /** Bytes. */
  size: number;
}

export interface NoteHits {
  hits: NoteHit[];
}

export interface NoteHit {
  path: string;
  /** From 0. */
  line: number;
  text: string;
}
