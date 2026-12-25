/* Made by scripts/graph.ts from backend/graphql-kb/site.graphql: change that. */

import { sites as client, type AskOptions } from "../sites";
import type { NoteHits } from "./note-types-types";
import type { Site, Sites } from "./site-types";

/** The knowledge bases this reader may read, and with `q` the lines that hold it. */
export function sites<T = Sites>(given: { q?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return client.ask("sites", "query sites($q: String) { sites(q: $q) { sites { slug title audience notes updated mine } hits { slug site path line text } } }", given, options);
}

/** One knowledge base with its notes. */
export function site<T = Site>(given: { slug: string }, options: AskOptions = {}): Promise<T> {
  return client.ask("site", "query site($slug: String!) { site(slug: $slug) { slug title audience vault { root name folderId notes { id path size mtime etag title aliases tags links { target embed } private } canvases { id path size mtime etag title aliases tags links { target embed } private } files { id path mime size } folders } } }", given, options);
}

/** The lines of a knowledge base's notes that hold every word of `q`. */
export function siteSearch<T = NoteHits>(given: { slug: string; q: string }, options: AskOptions = {}): Promise<T> {
  return client.ask("siteSearch", "query siteSearch($slug: String!, $q: String!) { siteSearch(slug: $slug, q: $q) { hits { path line text } } }", given, options);
}
