/* Editing together and sharing with people on other boxes: the web app's
 * half of backend/src/cloud/collab/ and backend/src/cloud/mesh/. */

import * as graph from "@/graph/cloud/mesh";
import type { Document as Edited, ShareReceived, ShareSent } from "@/graph/cloud/mesh-types";

export type { ShareEntry as RemoteEntry } from "@/graph/cloud/mesh-types";

export type Perm = "read" | "edit";

/** What the editor is editing. */
export interface DocMeta extends Edited {
  perm: Perm | "none";
}

/** A share sent from this box. */
export interface Outgoing extends ShareSent {
  perm: Perm;
  state: "unsent" | "pending" | "accepted" | "declined";
}

/** A share another box sent to the person here. */
export interface Incoming extends ShareReceived {
  perm: Perm;
  state: "pending" | "accepted" | "declined";
}

/** Where a file is edited together. */
export function editHref(file: number, share?: string): string {
  return share === undefined ? `/cloud/edit/${file}` : `/cloud/edit/${file}?share=${encodeURIComponent(share)}`;
}

export const collab = {
  doc: (file: number, share?: string, signal?: AbortSignal) =>
    graph.document<DocMeta>({ file, share }, { signal }),
  /** The y-sync WebSocket's address, without the room. */
  server: (): string => `${window.location.protocol === "https:" ? "wss" : "ws"}://${window.location.host}/cloud/api/collab`,
  params: (file: number, share?: string): Record<string, string> =>
    share === undefined ? { file: String(file) } : { file: String(file), share },
};

export const mesh = {
  box: (signal?: AbortSignal) => graph.meshBox({ signal }),
  shares: (fileId: number, signal?: AbortSignal) => graph.sharesSent<Outgoing[]>({ fileId }, { signal }),
  share: (fileId: number, to: string, perm: Perm) => graph.shareCreate<Outgoing>({ input: { fileId, to, perm } }),
  setPerm: (id: string, perm: Perm) => graph.shareUpdate({ id, input: { perm } }),
  unshare: (id: string) => graph.shareRemove({ id }),
  incoming: (signal?: AbortSignal) => graph.sharesReceived<Incoming[]>({ signal }),
  accept: (id: string) => graph.shareAccept<Incoming>({ id }),
  decline: (id: string) => graph.shareDecline<Incoming>({ id }),
  list: (id: string, folder?: number, signal?: AbortSignal) => graph.shareFolder({ id, folder }, { signal }),
  fileUrl: (id: string, file: number): string =>
    `/cloud/api/mesh/incoming/${encodeURIComponent(id)}/files/${file}`,
};

/** Text the editor opens: plain text, Markdown and notes. Office documents
 * go to LosOS Office instead, on the box that holds them. */
export function editable(name: string, mime?: string): boolean {
  if (mime !== undefined && mime.startsWith("text/")) return true;
  return /\.(md|markdown|txt|text|note|org|csv|tsv|log|ya?ml|toml|json|ini|conf)$/i.test(name);
}
