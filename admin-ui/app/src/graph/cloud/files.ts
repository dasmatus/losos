/* Made by scripts/graph.ts from backend/graphql-cloud/files.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { Entries, Entry, FileFavoriteInput, FileMoveInput, FileVersionRestoreInput, FileVersions, FilesDeleteInput, FilesDeleted, Folder, FolderCreateInput } from "./files-types";

/** A folder of the person's files and what is in it. The home folder is the empty path. */
export function folder<T = Folder>(given: { path: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("folder", "query folder($path: String!) { folder(path: $path) { folder { id path name dir size mtime etag mime checksum favorite } entries { id path name dir size mtime etag mime checksum favorite } } }", given, options);
}

/** One file or folder by its id, which stays the same when it moves. */
export function fileById<T = Entry>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("fileById", "query fileById($id: Int!) { fileById(id: $id) { id path name dir size mtime etag mime checksum favorite } }", given, options);
}

/** The files changed last. */
export function filesRecent<T = Entries>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("filesRecent", "query filesRecent { filesRecent { entries { id path name dir size mtime etag mime checksum favorite } } }", {}, options);
}

/** The files the person starred. */
export function filesFavorite<T = Entries>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("filesFavorite", "query filesFavorite { filesFavorite { entries { id path name dir size mtime etag mime checksum favorite } } }", {}, options);
}

/** Files and folders whose name holds `q`, 200 at most. */
export function filesSearch<T = Entries>(given: { q: string; limit?: number | null }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("filesSearch", "query filesSearch($q: String!, $limit: Int) { filesSearch(q: $q, limit: $limit) { entries { id path name dir size mtime etag mime checksum favorite } } }", given, options);
}

/** Pictures, films or recordings: `kind` is image, video or audio. */
export function filesMedia<T = Entries>(given: { kind?: string | null; limit?: number | null } = {}, options: AskOptions = {}): Promise<T> {
  return cloud.ask("filesMedia", "query filesMedia($kind: String, $limit: Int) { filesMedia(kind: $kind, limit: $limit) { entries { id path name dir size mtime etag mime checksum favorite } } }", given, options);
}

/** The earlier versions of a file. */
export function fileVersions<T = FileVersions>(given: { path: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("fileVersions", "query fileVersions($path: String!) { fileVersions(path: $path) { versions { mtime size file } } }", given, options);
}

/** Makes a folder. */
export function folderCreate<T = Entry>(given: { input: FolderCreateInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("folderCreate", "mutation folderCreate($input: FolderCreateInput!) { folderCreate(input: $input) { id path name dir size mtime etag mime checksum favorite } }", given, options);
}

/** Moves or renames a file or folder. */
export function fileMove<T = Entry>(given: { input: FileMoveInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("fileMove", "mutation fileMove($input: FileMoveInput!) { fileMove(input: $input) { id path name dir size mtime etag mime checksum favorite } }", given, options);
}

/** Copies a file or folder. */
export function fileCopy<T = Entry>(given: { input: FileMoveInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("fileCopy", "mutation fileCopy($input: FileMoveInput!) { fileCopy(input: $input) { id path name dir size mtime etag mime checksum favorite } }", given, options);
}

/** Puts files and folders in the trash. */
export function filesDelete<T = FilesDeleted>(given: { input: FilesDeleteInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("filesDelete", "mutation filesDelete($input: FilesDeleteInput!) { filesDelete(input: $input) { trashed { id original name dir size deleted } } }", given, options);
}

/** Stars a file, or takes the star away. */
export function fileFavorite<T = Entry>(given: { input: FileFavoriteInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("fileFavorite", "mutation fileFavorite($input: FileFavoriteInput!) { fileFavorite(input: $input) { id path name dir size mtime etag mime checksum favorite } }", given, options);
}

/** Brings an earlier version of a file back. */
export function fileVersionRestore<T = Entry>(given: { input: FileVersionRestoreInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("fileVersionRestore", "mutation fileVersionRestore($input: FileVersionRestoreInput!) { fileVersionRestore(input: $input) { id path name dir size mtime etag mime checksum favorite } }", given, options);
}
