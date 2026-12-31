/* Notes and knowledge bases: the web app's half of
 * backend/src/cloud/notes/. A note's text is a file like any other, read
 * and written through the files API. */

import { cacheDoc, docKeyFor, getPendingForKey, isNetworkError, queueOfflineEdit, readDoc, remotePut } from "@/offline/db";
import { insideUrl, isPackedCanvas } from "@/lib/canvas-files";
import type { AskOptions } from "@/graph/cookie";
import * as graph from "@/graph/cloud/notes";
import type { Hit, Source, VaultIndex } from "@/notes/vault";
import { CloudError, contentUrl, isAbort, joinPath } from "../api";

export type Audience = "anyone" | "box";

export interface Site {
  id: number;
  folderId: number;
  /** The folder now; null once it was deleted. */
  folder: string | null;
  slug: string;
  title: string;
  audience: Audience;
  created: number;
}

export const notes = {
  vault: (root: string, signal?: AbortSignal) => graph.vault<VaultIndex>({ path: root }, { signal }),
  search: (root: string, text: string, signal?: AbortSignal) => graph.vaultSearch<{ hits: Hit[] }>({ path: root, q: text }, { signal }),
  /** The folder holding .obsidian at or above `path`, or null. */
  root: (path: string, signal?: AbortSignal) => graph.vaultRoot({ path }, { signal }),
};

export const kb = {
  list: (signal?: AbortSignal) => graph.knowledgeBases<{ available: boolean; sites: Site[] }>({ signal, quiet: true }),
  create: (path: string, title: string, audience: Audience) => graph.knowledgeBaseCreate<Site>({ input: { path, title, audience } }),
  update: (id: number, change: { title?: string; audience?: Audience }) => graph.knowledgeBaseUpdate<Site>({ id, input: change }),
  remove: (id: number) => graph.knowledgeBaseRemove({ id }),
};

/** A site's address on this box. */
export function siteUrl(slug: string): string {
  return `${window.location.origin}/kb/${slug}/`;
}

/** Read a note's text. Opened documents are kept in IndexedDB; when the
 * box cannot be reached, the saved copy opens instead. */
export async function readText(path: string, { signal, quiet = false }: AskOptions = {}): Promise<{ text: string; etag: string }> {
  const key = docKeyFor(path);
  const serveCached = async (originalErr?: unknown): Promise<{ text: string; etag: string }> => {
    let saved = null;
    try {
      saved = await readDoc(key);
    } catch {
      /* no local copy */
    }
    if (saved !== null) return { text: saved.content, etag: saved.etag };
    if (originalErr !== undefined) throw originalErr;
    throw new CloudError(0, "network", "the box did not answer");
  };

  let pending = null;
  try {
    pending = await getPendingForKey(key);
  } catch {
    /* no local copy */
  }
  if (pending !== null) return serveCached();

  if (typeof navigator !== "undefined" && navigator.onLine === false) {
    return serveCached(new CloudError(0, "network", "the box did not answer"));
  }

  const init: RequestInit = { credentials: "same-origin", cache: "no-store" };
  if (signal !== undefined) init.signal = signal;
  let res: Response;
  try {
    res = await fetch(`${contentUrl(path)}${isPackedCanvas(path) ? "&unpack=1" : ""}`, init);
  } catch (err) {
    if (isAbort(err)) throw err;
    return serveCached(err);
  }
  if (res.status === 401) {
    if (!quiet) window.location.reload();
    throw new CloudError(401, "signIn", "signed out");
  }
  if (!res.ok) throw new CloudError(res.status, res.status === 404 ? "notFound" : "internal", res.statusText);
  let text: string;
  try {
    text = await res.text();
  } catch (err) {
    if (isAbort(err)) throw err;
    return serveCached(err);
  }
  const etag = (res.headers.get("etag") ?? "").replace(/^W\//, "").replace(/"/g, "");
  try {
    await cacheDoc(path, text, etag, key);
  } catch {
    /* offline copy not kept */
  }
  return { text, etag };
}

/** Write a note. `etag` refuses to overwrite a newer version; `create`
 * refuses to overwrite anything. Made while the box cannot be reached, the
 * change waits in the outbox and is sent when it answers. */
export async function writeText(path: string, text: string, options: { etag?: string; create?: boolean } = {}): Promise<void> {
  const key = docKeyFor(path);
  let cached = null;
  try {
    cached = await readDoc(key);
  } catch {
    /* no local copy */
  }
  const mode = options.create === true ? "create" : "update";
  const baseEtag = mode === "create" ? "" : (options.etag ?? cached?.etag ?? "");
  const queue = async (): Promise<void> =>
    queueOfflineEdit({ key, path, content: text, baseEtag, mode });

  if (typeof navigator !== "undefined" && navigator.onLine === false) {
    await queue();
    return;
  }

  let sentEtag: string | null = null;
  try {
    sentEtag = await remotePut(path, text, {
      ...(options.etag !== undefined && options.etag !== "" ? { ifMatch: options.etag } : {}),
      ...(options.create === true ? { ifNew: true } : {}),
    });
  } catch (err) {
    if (isAbort(err)) throw err;
    if (isNetworkError(err)) {
      await queue();
      return;
    }
    if (err instanceof CloudError && err.status === 401) {
      window.location.reload();
      throw err;
    }
    throw err;
  }
  try {
    await cacheDoc(path, text, sentEtag ?? cached?.etag ?? baseEtag, key);
  } catch {
    /* offline copy not kept */
  }
}

/** Where a note opens in the web app. */
export function noteHref(root: string, path: string, sub = ""): string {
  const params = new URLSearchParams({ vault: root, note: path });
  return `/cloud/notes?${params.toString()}${sub === "" ? "" : `#${encodeURIComponent(sub)}`}`;
}

/** The vault's text and files, from the person's own cloud. */
export function cloudSource(root: string): Source {
  return {
    text: async (path, signal) => (await readText(joinPath(root, path), { signal })).text,
    fileUrl: (path, inside) => (inside ? insideUrl(inside.id, inside.name) : contentUrl(joinPath(root, path))),
    href: (path, sub) => noteHref(root, path, sub),
    search: async (text, signal) => (await notes.search(root, text, signal)).hits,
  };
}
