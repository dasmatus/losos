/* Made by scripts/graph.ts from backend/graphql-cloud/files.graphql: change that. */

import type { Trashed } from "./account-types";

export interface Folder {
  folder: Entry;
  entries: Entry[];
}

export interface Entries {
  entries: Entry[];
}

export interface Entry {
  id: number;
  /** From the person's home, without a leading slash. */
  path: string;
  name: string;
  dir: boolean;
  /** Bytes. */
  size: number;
  /** Unix seconds. */
  mtime: number;
  etag: string;
  mime: string;
  /** `SHA1:<hex>`, for a file written through LosOS Cloud. */
  checksum: string | null;
  favorite: boolean;
}

export interface FileVersions {
  versions: FileVersion[];
}

export interface FileVersion {
  /** Unix seconds. It also names the version. */
  mtime: number;
  /** Bytes. */
  size: number;
  /** The id of the file it is a version of. */
  file: number;
}

export interface FilesDeleted {
  trashed: Trashed[];
}

export interface FolderCreateInput {
  path: string;
}

export interface FileMoveInput {
  from: string;
  to: string;
  /** Replace what is at `to`. */
  overwrite?: boolean | null;
}

export interface FilesDeleteInput {
  paths: string[];
}

export interface FileFavoriteInput {
  path: string;
  favorite: boolean;
}

export interface FileVersionRestoreInput {
  id: number;
  /** The version's own time, as `fileVersions` gives it. */
  mtime: number;
}
