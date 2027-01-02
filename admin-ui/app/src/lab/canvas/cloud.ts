/* Diagrams in LosOS Cloud: whether this box runs it (it answers for the
 * person), a folder's diagrams and folders, reading one, and saving one
 * back. A save names the version it read (`ifMatch`), so two tabs that edit
 * one file do not overwrite each other in silence: the second gets "changed
 * elsewhere" and chooses. LosOS Cloud's functions (src/graph/cloud/) are
 * asked quietly: the cloud app's reload the page on a 401, which would
 * throw away an unsaved diagram. */

import type { DocMeta } from "@/cloud/collab/api";
import { CloudError } from "@/cloud/error";
import { me } from "@/graph/cloud/account";
import { folder } from "@/graph/cloud/files";
import { document as room } from "@/graph/cloud/mesh";
import { isCanvas, isPackedCanvas } from "@/lib/canvas-files";

export interface CloudEntry {
  id: number;
  path: string;
  name: string;
  dir: boolean;
  size: number;
  mtime: number;
  etag: string;
}

export class CloudFail extends Error {
  readonly #status: number;
  get status() { return this.#status; }
  readonly #code: string;
  get code() { return this.#code; }
  constructor(
    status: number,
    code: string,
  ) {
    super(code);
    this.#status = status;
    this.#code = code;
  }
}

enum Api {
  Base = "/cloud/api",
}

function q(part: string): string {
  return encodeURIComponent(part);
}

/** `asked`, with a refusal thrown as this page's own error. */
async function orFail<T>(asked: Promise<T>): Promise<T> {
  try {
    return await asked;
  } catch (err) {
    throw err instanceof CloudError ? new CloudFail(err.status, err.code) : new CloudFail(0, "network");
  }
}

/** Whether LosOS Cloud answers for the person on this page. */
export async function probeCloud(): Promise<boolean> {
  try {
    return typeof (await me({ quiet: true })).login === "string";
  } catch {
    return false;
  }
}

/** One call to LosOS Cloud, with a refusal thrown as this page's own error. */
export async function api(path: string, init: RequestInit = {}): Promise<Response> {
  let res: Response;
  try {
    res = await fetch(`${Api.Base}${path}`, { credentials: "same-origin", cache: "no-store", ...init });
  } catch {
    throw new CloudFail(0, "network");
  }
  if (res.ok) return res;
  const said = (await res.json().catch(() => null)) as { code?: string } | null;
  throw new CloudFail(res.status, res.status === 401 ? "signIn" : res.status === 404 ? "notFound" : (said?.code ?? "internal"));
}

export async function listFolder(path: string): Promise<CloudEntry[]> {
  const { entries } = await orFail(folder({ path }, { quiet: true }));
  return entries
    .filter((e) => e.dir || isCanvas(e.name))
    .sort((a, b) => (a.dir === b.dir ? a.name.localeCompare(b.name) : a.dir ? -1 : 1));
}

export async function readFile(path: string): Promise<{ text: string; etag: string; id?: number }> {
  const res = await api(`/files/content?path=${q(path)}${isPackedCanvas(path) ? "&unpack=1" : ""}`);
  const text = await res.text();
  // The folder's listing has the file's number, which its live-editing
  // room goes by; a box without one opens the file all the same.
  const entry = await listFolder(parentOf(path)).then(
    (all) => all.find((e) => e.path === path),
    () => undefined,
  );
  const etag = (res.headers.get("ETag") ?? "").replace(/^W\//, "").replace(/"/g, "") || (entry?.etag ?? "");
  return { text, etag, ...(entry ? { id: entry.id } : {}) };
}

/** Writes the diagram. `etag`: the version this tab read (refused when the
 *  file changed since), or null for a new file (refused when one is there).
 *  Text for a `.canvasx` is packed by the box, with the pictures it names
 *  from LosOS Cloud and from the packed file `from`. */
export async function writeFile(path: string, body: string | Blob, etag: string | null, from?: string): Promise<CloudEntry> {
  const guard = etag ? `&ifMatch=${q(etag)}` : "&ifNew=1";
  const packs = isPackedCanvas(path) && typeof body === "string" ? `&pack=1${from === undefined ? "" : `&from=${q(from)}`}` : "";
  const type = typeof body === "string" ? "application/json" : "application/octet-stream";
  const res = await api(`/files/content?path=${q(path)}${guard}${packs}`, { method: "PUT", headers: { "Content-Type": type }, body });
  return (await res.json()) as CloudEntry;
}

export function parentOf(path: string): string {
  const cut = path.lastIndexOf("/");
  return cut < 0 ? "" : path.slice(0, cut);
}

export function joinPath(folder: string, name: string): string {
  return folder ? `${folder}/${name}` : name;
}

/** The room of file `id` (on another box: in share `share`), or null where
 *  this box edits files alone. */
export async function roomInfo(id: number, share?: string): Promise<DocMeta | null> {
  try {
    return await room<DocMeta>({ file: id, share }, { quiet: true });
  } catch {
    return null;
  }
}

/** The room's WebSocket, without the file. */
export function roomServer(): string {
  return `${window.location.protocol === "https:" ? "wss" : "ws"}://${window.location.host}${Api.Base}/collab`;
}
