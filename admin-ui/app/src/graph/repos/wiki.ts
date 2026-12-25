/* Made by scripts/graph.ts from backend/src/forge/graph/schema/wiki.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Wiki, WikiHits, WikiPage, WikiPageInput, Wikis } from "./wiki-types";

/** Every wiki the caller may read, and the pages `q` is in. */
export function wikis<T = Wikis>(given: { q?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return repos.ask("wikis", "query wikis($q: String) { wikis(q: $q) { wikis { owner repo full_name description visibility writable pages home updated { sha date author subject } html_url } hits { owner repo page title line text html_url } } }", given, options);
}

/** A repository's wiki. */
export function wiki<T = Wiki>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("wiki", "query wiki($owner: String!, $repo: String!) { wiki(owner: $owner, repo: $repo) { exists writable clone_url branch home updated { sha date author subject } pages { name title path size } } }", given, options);
}

/** The lines of a wiki `q` is in. */
export function wikiSearch<T = WikiHits>(given: { owner: string; repo: string; q?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("wikiSearch", "query wikiSearch($owner: String!, $repo: String!, $q: String) { wikiSearch(owner: $owner, repo: $repo, q: $q) { hits { owner repo page title line text html_url } } }", given, options);
}

/** One page. */
export function wikiPage<T = WikiPage>(given: { owner: string; repo: string; page: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("wikiPage", "query wikiPage($owner: String!, $repo: String!, $page: String!) { wikiPage(owner: $owner, repo: $repo, page: $page) { name title path sha commit text updated { sha date author subject } history { sha date author subject } sidebar sidebar_page footer footer_page } }", given, options);
}

/** Saves a page, unless someone else saved it since it was read. */
export function wikiPageSave<T = WikiPage>(given: { owner: string; repo: string; page: string; input: WikiPageInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("wikiPageSave", "mutation wikiPageSave($owner: String!, $repo: String!, $page: String!, $input: WikiPageInput!) { wikiPageSave(owner: $owner, repo: $repo, page: $page, input: $input) { name title path sha commit text updated { sha date author subject } history { sha date author subject } sidebar sidebar_page footer footer_page } }", given, options);
}

/** Deletes a page, unless it is no longer the one `sha` names. */
export function wikiPageDelete<T = boolean>(given: { owner: string; repo: string; page: string; sha?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("wikiPageDelete", "mutation wikiPageDelete($owner: String!, $repo: String!, $page: String!, $sha: String) { wikiPageDelete(owner: $owner, repo: $repo, page: $page, sha: $sha) }", given, options);
}
