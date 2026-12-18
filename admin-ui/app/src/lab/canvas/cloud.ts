/* Diagrams in LosOS Cloud: whether this box runs it (a signed-in GET
 * /cloud/api/me), a folder's diagrams and folders, reading one, and saving
 * one back. A save names the version it read (`ifMatch`), so two tabs that
 * edit one file do not overwrite each other in silence: the second gets
 * "changed elsewhere" and chooses. The API is LosOS Cloud's own
 * (backend/src/cloud/api.rs, src/cloud/api.ts); this page has its own small
 * client because the cloud app's reloads the page on a 401, which would
 * throw away an unsaved diagram. */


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
  constructor(
    readonly status: number,
    readonly code: string,
  ) {
    super(code);
  }
}

enum Api {
  Base = "/cloud/api",
}

function q(part: string): string {
  return encodeURIComponent(part);
}

async function call<T>(path: string, init: RequestInit = {}): Promise<T> {
  let res: Response;
  try {
    res = await fetch(Api.Base + path, { credentials: "same-origin", cache: "no-store", ...init });
  } catch {
    throw new CloudFail(0, "network");
  }
  const text = await res.text();
  let data: unknown = null;
  try {
    data = text ? JSON.parse(text) : null;
  } catch {
    data = null;
  }
  if (!res.ok) {
    const code = (data as { code?: string } | null)?.code;
    throw new CloudFail(res.status, res.status === 401 ? "signIn" : (code ?? "internal"));
  }
  return data as T;
}

/** Whether LosOS Cloud answers for the person on this page. */
export async function probeCloud(): Promise<boolean> {
  try {
    const r = await fetch(Api.Base + "/me", { credentials: "same-origin", cache: "no-store" });
    if (!r.ok) return false;
    const me = (await r.json()) as { login?: unknown };
    return typeof me.login === "string";
  } catch {
    return false;
  }
}

export class DiagramFiles {
  static readonly pattern = /\.canvas$/i;
}

export async function listFolder(path: string): Promise<CloudEntry[]> {
  const r = await call<{ entries: CloudEntry[] }>(`/files?path=${q(path)}`);
  return r.entries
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
  return call<CloudEntry>(`/files/content?path=${q(path)}${guard}`, {
    method: "PUT",
    headers: { "Content-Type": "application/json" },
    body: text,
  });
}

export function parentOf(path: string): string {
  const cut = path.lastIndexOf("/");
  return cut < 0 ? "" : path.slice(0, cut);
}

export function joinPath(folder: string, name: string): string {
  return folder ? `${folder}/${name}` : name;
}

/** What the live-editing room says about a file (backend/src/cloud/collab/routes.rs). */
export interface RoomInfo {
  name: string;
  /** Whose file it is: their name, and for a file on another box their address. */
  owner: string;
  ownerAddress?: string;
  /** The box that holds the file. */
  box: string;
  perm: "read" | "edit" | "none";
  /** The file is on another box, shared with the person here. */
  remote: boolean;
  me: { name: string; address: string };
}

/** The room of file `id` (on another box: in share `share`), or null where
 *  this box edits files alone. */
export async function roomInfo(id: number, share?: string): Promise<RoomInfo | null> {
  try {
    return await call<RoomInfo>(`/collab/doc?${share === undefined ? "" : `share=${q(share)}&`}file=${id}`);
  } catch {
    return null;
  }
}

/** The room's WebSocket, without the file. */
export function roomServer(): string {
  return `${window.location.protocol === "https:" ? "wss" : "ws"}://${window.location.host}${Api.Base}/collab`;
}
