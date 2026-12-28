/* Made by scripts/graph.ts from backend/graphql-cloud/notes.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { NoteHits, Vault } from "./note-types-types";
import type { KnowledgeBase, KnowledgeBaseCreateInput, KnowledgeBaseUpdateInput, KnowledgeBases, VaultRoot } from "./notes-types";

/** The notes in a folder, with their links and tags. */
export function vault<T = Vault>(given: { path: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("vault", "query vault($path: String!) { vault(path: $path) { root name folderId notes { id path size mtime etag title aliases tags links { target embed } private } canvases { id path size mtime etag title aliases tags links { target embed } private } files { id path mime size } folders } }", given, options);
}

/** The lines of a vault's notes that hold every word of `q`. */
export function vaultSearch<T = NoteHits>(given: { path: string; q: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("vaultSearch", "query vaultSearch($path: String!, $q: String!) { vaultSearch(path: $path, q: $q) { hits { path line text } } }", given, options);
}

/** Which vault a note or folder belongs to. */
export function vaultRoot<T = VaultRoot>(given: { path: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("vaultRoot", "query vaultRoot($path: String!) { vaultRoot(path: $path) { root } }", given, options);
}

/** The person's knowledge bases, and whether this box can publish one. */
export function knowledgeBases<T = KnowledgeBases>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("knowledgeBases", "query knowledgeBases { knowledgeBases { available sites { id folderId folder slug title audience created } } }", {}, options);
}

/** Publishes a folder of notes as a knowledge base. */
export function knowledgeBaseCreate<T = KnowledgeBase>(given: { input: KnowledgeBaseCreateInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("knowledgeBaseCreate", "mutation knowledgeBaseCreate($input: KnowledgeBaseCreateInput!) { knowledgeBaseCreate(input: $input) { id folderId folder slug title audience created } }", given, options);
}

/** Changes a knowledge base's title or who may read it. */
export function knowledgeBaseUpdate<T = KnowledgeBase>(given: { id: number; input: KnowledgeBaseUpdateInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("knowledgeBaseUpdate", "mutation knowledgeBaseUpdate($id: Int!, $input: KnowledgeBaseUpdateInput!) { knowledgeBaseUpdate(id: $id, input: $input) { id folderId folder slug title audience created } }", given, options);
}

/** Stops publishing a knowledge base. The notes stay. */
export function knowledgeBaseRemove<T = boolean>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("knowledgeBaseRemove", "mutation knowledgeBaseRemove($id: Int!) { knowledgeBaseRemove(id: $id) }", given, options);
}
