/* Made by scripts/graph.ts from backend/graphql-office/office-types.graphql: change that. */

export interface OfficeTypes {
  extensions: OfficeType[];
}

export interface OfficeType {
  extension: string;
  /** `native`, `import` or `view`. */
  mode: string;
  edit: boolean;
  /** What an import becomes, `paper` or `slides`. */
  importTarget: string | null;
}

export interface OfficeDocument {
  /** `native`, `import` or `view`. */
  kind: string;
  fileId: string;
  name: string;
  /** For a native document: whether the person may change it. */
  writable: boolean | null;
  extension: string;
  importTarget: string | null;
}

export interface OfficeImport {
  html: string;
  /** The name of the file that was read. */
  name: string;
  target: string;
}

export interface OfficeFileInput {
  fileId: string;
}
