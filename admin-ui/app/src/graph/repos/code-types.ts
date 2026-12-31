/* Made by scripts/graph.ts from backend/src/forge/graph/schema/code.graphql: change that. */

import type { Login } from "./accounts-types";
import type { FileDiff } from "./pulls-types";

export interface Branch {
  name: string;
  default: boolean;
  commit: BranchCommit;
}

export interface BranchCommit {
  sha: string;
  subject: string | null;
  date: string | null;
  author: string | null;
}

export interface Contents {
  /** `dir`, `file` or `symlink`. */
  type: string;
  path: string;
  /** None in a repository with no commit. */
  commit: string | null;
  entries: Entry[] | null;
  name: string | null;
  sha: string | null;
  size: number | null;
  binary: boolean | null;
  /** Whether the file is longer than what is here. */
  truncated: boolean | null;
  text: string | null;
  /** A binary file's bytes in Base64. */
  content: string | null;
}

export interface Entry {
  name: string;
  path: string;
  /** `dir`, `file`, `symlink` or `submodule`. */
  type: string;
  sha: string;
  /** None for a folder. */
  size: number | null;
}

export interface Commit {
  sha: string;
  author: CommitAuthor;
  date: string;
  subject: string;
  body: string;
}

export interface CommitPage {
  sha: string;
  author: CommitAuthor;
  date: string;
  subject: string;
  body: string;
  /** None for a first commit, more than one for a merge. */
  parents: string[];
  files: FileDiff[];
  /** The branch asked with `ref`, or the default one; null when it does not hold the commit. */
  branch: BranchSince | null;
}

export interface BranchSince {
  name: string;
  /** The commit the branch is at. */
  sha: string;
  /** How many commits the branch has after this one. */
  ahead_by: number;
}

export interface CommitAuthor {
  name: string;
  email: string;
}

export interface Checks {
  /** What the checks add up to: `none`, `pending`, `success` or `failure`. */
  state: string;
  statuses: Check[];
}

export interface Check {
  context: string;
  /** `pending`, `running`, `success`, `failure`, `error`, `cancelled` or `warning`. */
  state: string;
  description: string;
  targetUrl: string;
  creator: string;
  created: string;
  updated: string;
}

export interface Worktree {
  id: number;
  owner: Login;
  computer: string;
  name: string;
  branch: string;
  head: string;
  branch_exists: boolean;
  /** The branch has moved on from this checkout. */
  behind_branch: boolean;
  updated_at: string;
}

export interface CheckInput {
  /** `pending`, `running`, `success`, `failure`, `error`, `cancelled` or `warning`. */
  state: string;
  context?: string | null;
  description?: string | null;
  targetUrl?: string | null;
}

export interface WorktreeInput {
  name: string;
  computer?: string | null;
  branch: string;
}

export interface RestoreInput {
  branch: string;
  /** The branch's commit the caller saw; refused if it has moved. */
  head_commit_id: string;
}
