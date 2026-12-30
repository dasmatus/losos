/* Made by scripts/graph.ts from backend/src/forge/graph/schema/pulls.graphql: change that. */

import type { Login } from "./accounts-types";
import type { Commit } from "./code-types";
import type { Asset, PullSummary, RepoLabel } from "./repo-issues-types";
import type { Reviewer } from "./reviews-types";

export interface Pull {
  number: number;
  title: string;
  body: string;
  user: Login;
  state: string;
  labels: RepoLabel[];
  assignees: Login[];
  created_at: string;
  updated_at: string;
  closed_at: string | null;
  html_url: string;
  assets: Asset[];
  pull_request: PullSummary | null;
  merged: boolean;
  merged_by: Login | null;
  merged_at: string | null;
  merge_commit_sha: string | null;
  head: PullEnd;
  base: PullEnd;
  merge_base: string | null;
  ahead_by: number;
  behind_by: number;
  /** Not known once it is merged or closed, or when a branch is gone. */
  mergeable: boolean | null;
  /** The files both sides changed in ways that do not fit together. */
  conflicts: string[];
  fast_forward: boolean;
  reviewers: Reviewer[];
  worktree: PullWorktree | null;
  comments: number;
  review_comments: number;
  /** How many files it changes. */
  changed_files: number;
  can_merge: boolean;
  permission: string;
  /** The commit a merge made, in the merge's own answer. */
  sha: string | null;
}

export interface PullEnd {
  ref: string | null;
  sha: string | null;
}

export interface PullWorktree {
  id: number;
  owner: Login;
  computer: string;
  name: string;
  head: string;
  updated_at: string;
}

export interface FileDiff {
  filename: string;
  previous_filename: string | null;
  /** `added`, `modified`, `deleted`, `renamed`, `copied` or `changed`. */
  status: string;
  additions: number;
  deletions: number;
  binary: boolean;
  patch: string | null;
  too_large: boolean;
  /** Whether its bytes changed, not only its name or its mode. */
  content_changed: boolean;
  /** `executable` or `not_executable`, when its mode changed. */
  mode_change: string | null;
}

export interface Compare {
  base: PullEnd;
  head: PullEnd;
  merge_base: string | null;
  ahead_by: number;
  behind_by: number;
  mergeable: boolean;
  commits: Commit[];
  files: FileDiff[];
}

export interface NewPullInput {
  title: string;
  body?: string | null;
  head: string;
  base: string;
}

export interface PullEditInput {
  title?: string | null;
  body?: string | null;
  base?: string | null;
  /** `open` or `closed`. */
  state?: string | null;
}

export interface MergeInput {
  /** `merge` (when left out), `squash` or `fast-forward`. */
  style?: string | null;
  message?: string | null;
  /** The commit the caller saw as the head: a newer one is not merged. */
  head_commit_id?: string | null;
  delete_branch?: boolean | null;
}
