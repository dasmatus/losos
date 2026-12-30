/* Made by scripts/graph.ts from backend/src/forge/graph/schema/repo-issues.graphql: change that. */

import type { Login } from "./accounts-types";
import type { PullOverview } from "./pull-lists-types";

export interface RepoIssue {
  number: number;
  title: string;
  body: string;
  user: Login;
  /** `open` or `closed`. */
  state: string;
  labels: RepoLabel[];
  assignees: Login[];
  created_at: string;
  updated_at: string;
  closed_at: string | null;
  html_url: string;
  assets: Asset[];
  /** Its name in the issue tracker, when one issue is asked for. */
  key: string | null;
  /** Set when it is a pull request. */
  pull_request: PullSummary | null;
  /** Set by the list of pull requests alone. */
  overview: PullOverview | null;
}

export interface PullSummary {
  head: string | null;
  base: string | null;
  merged: boolean;
  /** Not ready to merge yet. */
  draft: boolean;
  merge_commit_sha: string | null;
}

export interface RepoLabel {
  id: number;
  name: string;
  color: string;
  description: string;
}

export interface Asset {
  uuid: string;
  name: string;
  size: number;
  created_at: string;
  browser_download_url: string;
}

export interface RepoComment {
  id: number;
  user: Login;
  body: string;
  created_at: string;
  updated_at: string;
  /** When its words were last changed. */
  edited_at: string | null;
}

export interface RepoCommentInput {
  body: string;
}
