/* Made by scripts/graph.ts from backend/src/forge/graph/schema/repos.graphql: change that. */

import type { Login } from "./accounts-types";

export interface Repo {
  id: number;
  owner: Login;
  name: string;
  full_name: string;
  description: string;
  private: boolean;
  /** `private`, `internal` or `public`. */
  visibility: string;
  default_branch: string;
  /** Whether LosOS Reviewer reads its pull requests. */
  ai_review: boolean;
  /** Its room in LosOS Chat, and the server that knows the room. */
  chat_room: string | null;
  chat_via: string | null;
  /** An import from another forge that has not finished, or that stopped. */
  importing: RepoImport | null;
  empty: boolean;
  fork: boolean;
  parent_id: number | null;
  html_url: string;
  clone_url: string;
  created: string;
  updated: string;
  /** What the caller may do: `read`, `write` or `admin`. */
  permission: string;
  permissions: Permissions;
}

export interface Permissions {
  admin: boolean;
  push: boolean;
  pull: boolean;
}

export interface RepoSearch {
  ok: boolean;
  data: Repo[];
}

export interface Collaborator {
  id: number;
  login: string;
  full_name: string;
  email: string;
  is_admin: boolean;
  is_bot: boolean;
  matrix_id: string | null;
  created: string;
  /** `read`, `write` or `admin`. */
  permission: string;
}

export interface NewRepoInput {
  name: string;
  description?: string | null;
  private?: boolean | null;
  visibility?: string | null;
  default_branch?: string | null;
  /** Start it with a README. */
  auto_init?: boolean | null;
}

export interface RepoImport {
  /** `owner/name` on GitHub, `gitlab.com/owner/name` elsewhere. */
  source: string;
  /** What the site is called. */
  site: string;
  /** `waiting`, `code`, `issues`, `pulls`, `comments`, `checks` or `failed`. */
  phase: string;
  /** How many issues, pull requests and comments are here. */
  count: number;
  /** Why it stopped: `missing`, `token`, `limit`, `network`, `restart` or `box`. */
  trouble: string | null;
}

export interface RepoImportInput {
  /** Like `https://gitlab.com/owner/name`. */
  address: string;
  /** A token of the site that may read it, or `name:token`; used once and not kept. */
  token?: string | null;
  /** What it is called here; as there when left out. */
  name?: string | null;
  visibility?: string | null;
}

export interface RepoImportFindInput {
  /** Of a repository, a person or a group. */
  address: string;
  token?: string | null;
}

export interface RepoImportFound {
  site: string;
  source: string;
  /** Whether it is a person or a group, and not a repository. */
  profile: boolean;
  repos: RepoImportChoice[];
}

export interface RepoImportChoice {
  /** What it will be called here. */
  name: string;
  source: string;
  description: string;
  /** Not everybody may read it there, so it will be private here. */
  private: boolean;
  fork: boolean;
  /** The caller has a repository of this name already. */
  taken: boolean;
}

export interface RepoImportManyInput {
  /** Of a person or a group. */
  address: string;
  token?: string | null;
  /** Which ones, by `RepoImportChoice.name`. */
  names: string[];
  /** For those anybody may read there; the others are private. */
  visibility?: string | null;
}

export interface RepoImportStarted {
  repos: Repo[];
  /** The ones that could not be made. */
  left: RepoImportLeft[];
}

export interface RepoImportLeft {
  name: string;
  why: string;
}

export interface RepoEditInput {
  name?: string | null;
  description?: string | null;
  private?: boolean | null;
  visibility?: string | null;
  default_branch?: string | null;
  /** The chat room's ID, or nothing between the quotes for none. */
  chat_room?: string | null;
}

export interface CollaboratorInput {
  /** `read`, `write` (when left out) or `admin`. */
  permission?: string | null;
}
