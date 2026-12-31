/* Made by scripts/graph.ts from backend/graphql/search.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { CloudFiles, CloudTextHits, ContactsSuggest, GitRepos, ReposTextHits, Search } from "./search-types";

/** People to write to: the person's contacts and the people on this box, best match first. */
export function contactsSuggest<T = ContactsSuggest>(given: { q?: string | null; want?: string | null; limit?: number | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("contactsSuggest", "query contactsSuggest($q: String, $want: String, $limit: Int) { contactsSuggest(q: $q, want: $want, limit: $limit) { contacts { key source name picture emails matrixId meshAddress contactId account boxName } } }", given, options);
}

/** Search everything the person may read: LosOS Cloud files, LosOS Repos code, their mail and their chat rooms, each hit graded by the box's visibilities. */
export function search<T = Search>(given: { q: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("search", "query search($q: String!) { search(q: $q) { hits { path snippet source } } }", given, options);
}

/** Files in LosOS Cloud whose text holds the words. */
export function cloudSearchText<T = CloudTextHits>(given: { q: string; limit?: number | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("cloudSearchText", "query cloudSearchText($q: String!, $limit: Int) { cloudSearchText(q: $q, limit: $limit) { available reason partial hits { path snippet } } }", given, options);
}

/** Lines on the repositories' default branches that hold the words. */
export function reposSearchCode<T = ReposTextHits>(given: { q: string; limit?: number | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("reposSearchCode", "query reposSearchCode($q: String!, $limit: Int) { reposSearchCode(q: $q, limit: $limit) { available reason partial hits { owner repo branch path line snippet } } }", given, options);
}

/** One folder of LosOS Cloud, or with q the files and folders anywhere whose name holds the words. */
export function cloudListFolder<T = CloudFiles>(given: { path?: string | null; q?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("cloudListFolder", "query cloudListFolder($path: String, $q: String) { cloudListFolder(path: $path, q: $q) { available path query entries { name path id folder size } more reason } }", given, options);
}

/** LosOS Repos repositories, or those whose name or description holds the words. */
export function reposList<T = GitRepos>(given: { q?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("reposList", "query reposList($q: String) { reposList(q: $q) { available repos { owner name private description } reason } }", given, options);
}
