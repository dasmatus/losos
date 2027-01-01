/* Made by scripts/graph.ts from backend/src/forge/graph/schema/pulls.graphql: change that. */

import type { Login } from "./accounts-types";
import type { Commit } from "./code-types";
import type { Asset, PullSummary, RepoLabel } from "./repo-issues-types";
import type { Reviewer } from "./reviews-types";

export interface AutoMerge {
  /** Who turned it on, and whom it merges as. */
  user: Login;
  /** `merge`, `squash` or `fast-forward`. */
  style: string;
  delete_branch: boolean;
  since: string;
  /** `draft`, `conflict`, `behind`, `changes` or `checks`; null when nothing. */
  waits_for: string | null;
}

export interface ClosedIssue {
  key: string;
  title: string;
  /** Whether it is finished already. */
  closed: boolean;
}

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
  /** Set while it merges by itself once nothing is in the way. */
  auto_merge: AutoMerge | null;
  /** The issues it says it closes, those the reader may see. */
  closes: ClosedIssue[];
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
  /** What the base branch wants a description to start as. */
  template: string | null;
}

export interface NewPullInput {
  title: string;
  body?: string | null;
  head: string;
  base: string;
  draft?: boolean | null;
}

export interface PullEditInput {
  title?: string | null;
  body?: string | null;
  base?: string | null;
  /** `open` or `closed`. */
  state?: string | null;
  /** Back to a draft, or ready. */
  draft?: boolean | null;
}

export interface PullLabelsInput {
  /** By name; one the repository lacks is made. */
  labels: string[];
}

export interface PullAssigneesInput {
  /** By login. */
  assignees: string[];
}

export interface AutoMergeInput {
  /** `merge` (when left out), `squash` or `fast-forward`. */
  style?: string | null;
  /** The commit the caller saw as the head. */
  head_commit_id?: string | null;
  delete_branch?: boolean | null;
}

export interface MergeInput {
  /** `merge` (when left out), `squash` or `fast-forward`. */
  style?: string | null;
  message?: string | null;
  /** The commit the caller saw as the head: a newer one is not merged. */
  head_commit_id?: string | null;
  delete_branch?: boolean | null;
}
