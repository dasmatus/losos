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
