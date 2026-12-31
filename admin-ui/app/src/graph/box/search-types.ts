/* Made by scripts/graph.ts from backend/graphql/search.graphql: change that. */

export interface ContactsSuggest {
  contacts: ContactSuggestion[];
}

export interface ContactSuggestion {
  key: string;
  source: string;
  name: string;
  picture: string | null;
  emails: string[];
  matrixId: string | null;
  meshAddress: string | null;
  contactId: string | null;
  /** Their account in this box's LosOS Repos. */
  account: string | null;
  /** The box they are on, when it is another one. */
  boxName: string | null;
}

export interface Search {
  hits: TagSearchHit[];
}

export interface TagSearchHit {
  path: string;
  snippet: string[];
  source: string;
}

export interface CloudTextHits {
  available: boolean;
  reason: string | null;
  partial: boolean | null;
  hits: CloudTextHit[] | null;
}

export interface CloudTextHit {
  path: string;
  snippet: string[];
}

export interface ReposTextHits {
  available: boolean;
  reason: string | null;
  partial: boolean | null;
  hits: ReposTextHit[] | null;
}

export interface ReposTextHit {
  owner: string;
  repo: string;
  branch: string;
  path: string;
  line: number;
  snippet: string[];
}

export interface CloudFiles {
  available: boolean;
  path: string;
  query: string | null;
  entries: CloudEntry[];
  more: boolean | null;
  reason: string | null;
}

export interface CloudEntry {
  name: string;
  /** From the top of LosOS Cloud: '/Documents/plan.pdf'. */
  path: string;
  id: number;
  folder: boolean;
  size: number | null;
}

export interface GitRepos {
  available: boolean;
  repos: GitRepo[];
  reason: string | null;
}

export interface GitRepo {
  owner: string;
  name: string;
  private: boolean;
  description: string;
}
