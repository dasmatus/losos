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

export class DiagramFiles {
  static readonly #pattern = /\.canvas$/i;
  static get pattern() { return DiagramFiles.#pattern; }
}

export async function listFolder(path: string): Promise<CloudEntry[]> {
  const { entries } = await orFail(folder({ path }, { quiet: true }));
  return entries
    .filter((e) => e.dir || DiagramFiles.pattern.test(e.name))
    .sort((a, b) => (a.dir === b.dir ? a.name.localeCompare(b.name) : a.dir ? -1 : 1));
}

export async function readFile(path: string): Promise<{ text: string; etag: string; id?: number }> {
  let res: Response;
  try {
    res = await fetch(`${Api.Base}/files/content?path=${q(path)}`, { credentials: "same-origin", cache: "no-store" });
  } catch {
    throw new CloudFail(0, "network");
  }
  if (!res.ok) throw new CloudFail(res.status, res.status === 401 ? "signIn" : res.status === 404 ? "notFound" : "internal");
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
 *  file changed since), or null for a new file (refused when one is there). */
export async function writeFile(path: string, text: string, etag: string | null): Promise<CloudEntry> {
  const guard = etag ? `&ifMatch=${q(etag)}` : "&ifNew=1";
  let res: Response;
  try {
    res = await fetch(`${Api.Base}/files/content?path=${q(path)}${guard}`, {
      method: "PUT",
      credentials: "same-origin",
      cache: "no-store",
      headers: { "Content-Type": "application/json" },
      body: text,
    });
  } catch {
    throw new CloudFail(0, "network");
  }
  const said = (await res.json().catch(() => null)) as (CloudEntry & { code?: string }) | null;
  if (!res.ok) throw new CloudFail(res.status, res.status === 401 ? "signIn" : (said?.code ?? "internal"));
  return said as CloudEntry;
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
