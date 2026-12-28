/* Made by scripts/graph.ts from backend/graphql-office/folder.graphql: change that. */

export interface OfficeFiles {
  files: OfficeFile[];
}

export interface OfficeFile {
  id: string;
  name: string;
  folder: string;
  /** Bytes. */
  size: number;
  /** Unix milliseconds. */
  modified: number;
  writable: boolean;
  mode: string;
  importTarget: string | null;
}
