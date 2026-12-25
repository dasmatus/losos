/* Made by scripts/graph.ts from backend/graphql-cloud/mesh.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { Document, MeshBox, ShareCreateInput, ShareEntry, ShareReceived, ShareSent, ShareUpdateInput } from "./mesh-types";

/** What the editor is editing: a file here, or with `share` a file on another box. */
export function document<T = Document>(given: { file: number; share?: string | null }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("document", "query document($file: Int!, $share: String) { document(file: $file, share: $share) { name owner ownerAddress box perm remote linked me { name address } } }", given, options);
}

/** This box as other boxes know it, and the person's address on it. */
export function meshBox<T = MeshBox>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("meshBox", "query meshBox { meshBox { name key me } }", {}, options);
}

/** What the person shared with people on other boxes. */
export function sharesSent<T = ShareSent[]>(given: { fileId?: number | null } = {}, options: AskOptions = {}): Promise<T> {
  return cloud.ask("sharesSent", "query sharesSent($fileId: Int) { sharesSent(fileId: $fileId) { id owner ownerAddress ownerName fileId name folder recipient remote perm state created } }", given, options);
}

/** What people on other boxes shared with the person. */
export function sharesReceived<T = ShareReceived[]>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("sharesReceived", "query sharesReceived { sharesReceived { id remote ownerRemote ownerName recipient name fileId folder size perm state created unsynced } }", {}, options);
}

/** What is in a shared folder, read from the other box. */
export function shareFolder<T = ShareEntry[]>(given: { id: string; folder?: number | null }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("shareFolder", "query shareFolder($id: String!, $folder: Int) { shareFolder(id: $id, folder: $folder) { id name folder size etag parent } }", given, options);
}

/** Shares a file or folder with someone on another box. */
export function shareCreate<T = ShareSent>(given: { input: ShareCreateInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("shareCreate", "mutation shareCreate($input: ShareCreateInput!) { shareCreate(input: $input) { id owner ownerAddress ownerName fileId name folder recipient remote perm state created } }", given, options);
}

/** Changes what a share allows. */
export function shareUpdate<T = boolean>(given: { id: string; input: ShareUpdateInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("shareUpdate", "mutation shareUpdate($id: String!, $input: ShareUpdateInput!) { shareUpdate(id: $id, input: $input) }", given, options);
}

/** Takes a share back. */
export function shareRemove<T = boolean>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("shareRemove", "mutation shareRemove($id: String!) { shareRemove(id: $id) }", given, options);
}

/** Takes what someone shared. */
export function shareAccept<T = ShareReceived>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("shareAccept", "mutation shareAccept($id: String!) { shareAccept(id: $id) { id remote ownerRemote ownerName recipient name fileId folder size perm state created unsynced } }", given, options);
}

/** Turns down what someone shared. */
export function shareDecline<T = ShareReceived>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("shareDecline", "mutation shareDecline($id: String!) { shareDecline(id: $id) { id remote ownerRemote ownerName recipient name fileId folder size perm state created unsynced } }", given, options);
}
