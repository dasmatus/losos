/* The web app's half of LosOS Cloud's API: its GraphQL functions
 * (src/graph/cloud/) under the names the pages use, and the routes that
 * carry a file's bytes.
 *
 * nginx signs the person in with LosOS Login before any of these reach the
 * service, so a call carries no token: the browser's session cookie does
 * it. A call that comes back 401 means the session ran out, and the page
 * reloads into the sign-in page. Paths are relative to the person's home,
 * `/`-separated with no leading slash; the home itself is "". */
import { CloudError } from "./error";
export { CloudError } from "./error";

import * as account from "@/graph/cloud/account";
import * as files from "@/graph/cloud/files";
import type { Entry } from "@/graph/cloud/files-types";
import * as pictures from "@/graph/cloud/photos";
import type * as Pictures from "@/graph/cloud/photos-types";
import { CloudError } from "./error";

export type { Connection as Flow, Device, Me, Trashed } from "@/graph/cloud/account-types";
export type { Entry, FileVersion as Version } from "@/graph/cloud/files-types";
export type { Photo, PhotoIndex, PhotoPerson as Person } from "@/graph/cloud/photos-types";
export { CloudError } from "./error";

const BASE = "/cloud/api";

export interface PhotoField extends Pictures.PhotoField {
  group: "picture" | "camera" | "place" | "other";
}

export interface PhotoDetails extends Pictures.PhotoDetails {
  fields: PhotoField[] | null;
}

function signedOut(): never {
  window.location.reload();
  throw new CloudError(401, "signIn", "signed out");
}

const q = (path: string): string => encodeURIComponent(path);

export const cloud = {
  me: (signal?: AbortSignal) => account.me({ signal }),
  list: (path: string, signal?: AbortSignal) => files.folder({ path }, { signal }),
  byId: (id: number, signal?: AbortSignal) => files.fileById({ id }, { signal }),
  mkdir: (path: string) => files.folderCreate({ input: { path } }),
  move: (from: string, to: string, overwrite = false) => files.fileMove({ input: { from, to, overwrite } }),
  copy: (from: string, to: string, overwrite = false) => files.fileCopy({ input: { from, to, overwrite } }),
  remove: (paths: string[]) => files.filesDelete({ input: { paths } }),
  favorite: (path: string, favorite: boolean) => files.fileFavorite({ input: { path, favorite } }),
  recent: (signal?: AbortSignal) => files.filesRecent({ signal }),
  favorites: (signal?: AbortSignal) => files.filesFavorite({ signal }),
  search: (text: string, signal?: AbortSignal) => files.filesSearch({ q: text }, { signal }),
  media: (signal?: AbortSignal) => files.filesMedia({ kind: "image", limit: 2000 }, { signal }),
  photos: (signal?: AbortSignal) => pictures.photos({ signal }),
  photo: (id: number, signal?: AbortSignal) => pictures.photo<PhotoDetails>({ id }, { signal }),
  namePerson: (id: number, name: string) => pictures.photoPersonName({ id, input: { name } }),
  versions: (path: string, signal?: AbortSignal) => files.fileVersions({ path }, { signal }),
  restoreVersion: (id: number, mtime: number) => files.fileVersionRestore({ input: { id, mtime } }),
  trash: (signal?: AbortSignal) => account.trash({ signal }),
  restore: (id: number) => account.trashRestore({ input: { id } }),
  purge: (id: number) => account.trashDelete({ input: { id } }),
  emptyTrash: () => account.trashEmpty(),
  devices: (signal?: AbortSignal) => account.devices({ signal }),
  revokeDevice: (id: number) => account.deviceRevoke({ id }),
  flow: (token: string, signal?: AbortSignal) => account.connection({ token }, { signal }),
  grant: (token: string) => account.connectionGrant({ token }),
  grantV1: (client: string) => account.appPasswordCreate({ input: { client } }),
};

export const contentUrl = (path: string, download = false): string =>
  `${BASE}/files/content?path=${q(path)}${download ? "&download=1" : ""}`;

export const versionUrl = (id: number, mtime: number): string => `${BASE}/files/versions/${id}/${mtime}`;

export const previewUrl = (entry: Pick<Entry, "id" | "etag">, size: number): string =>
  `${BASE}/preview/${entry.id}?size=${size}&v=${encodeURIComponent(entry.etag)}`;

export const faceUrl = (face: number): string => `${BASE}/photos/faces/${face}`;

/** The thumbnail kinds the service renders (backend/src/cloud/preview.rs). */
export function hasPreview(entry: Entry): boolean {
  return (
    !entry.dir &&
    ["image/jpeg", "image/png", "image/gif", "image/webp", "image/bmp", "image/tiff"].includes(entry.mime)
  );
}

/**
 * Upload one file with progress. XMLHttpRequest because fetch reports no
 * upload progress, and a phone's video is gigabytes. `ifNew` refuses to
 * replace a file that is already there (409/412 comes back as "exists").
 * `pack` sends a new LosOS Office document's MDX for a `.paperx`,
 * `.slidesx` or `.tmpltx` path, and the box packs it into that one file.
 */
export function upload(
  path: string,
  file: Blob,
  options: { mtime?: number; ifNew?: boolean; pack?: boolean; onProgress?: (sent: number, total: number) => void } = {},
): { done: Promise<Entry>; abort: () => void } {
  const xhr = new XMLHttpRequest();
  let url = `${BASE}/files/content?path=${q(path)}`;
  if (options.mtime !== undefined) url += `&mtime=${Math.floor(options.mtime)}`;
  if (options.ifNew === true) url += "&ifNew=1";
  if (options.pack === true) url += "&pack=1";
  const done = new Promise<Entry>((resolve, reject) => {
    xhr.open("PUT", url);
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable) options.onProgress?.(event.loaded, event.total);
    };
    xhr.onload = () => {
      if (xhr.status === 401) signedOut();
      let data: { error?: string; code?: string } & Partial<Entry> = {};
      try {
        data = JSON.parse(xhr.responseText) as typeof data;
      } catch {
        data = {};
      }
      if (xhr.status >= 200 && xhr.status < 300) resolve(data as Entry);
      // Over HTTP/2 there is no status text: the number, then.
      else reject(new CloudError(xhr.status, data.code ?? "internal", data.error ?? (xhr.statusText || `HTTP ${xhr.status}`)));
    };
    xhr.onerror = () => reject(new CloudError(0, "network", "the box did not answer"));
    xhr.onabort = () => reject(new CloudError(0, "aborted", "cancelled"));
    xhr.send(file);
  });
  return { done, abort: () => xhr.abort() };
}

export function joinPath(folder: string, name: string): string {
  return folder === "" ? name : `${folder}/${name}`;
}

export function parentOf(path: string): string {
  const cut = path.lastIndexOf("/");
  return cut < 0 ? "" : path.slice(0, cut);
}

export function nameOf(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}

export function isAbort(err: unknown): boolean {
  return err instanceof DOMException && err.name === "AbortError";
}
