/* Made by scripts/graph.ts from backend/src/forge/graph/schema/tracker-talk.graphql: change that. */

import type { WorkflowState } from "./workflow-types";

export interface TrackerComment {
  id: number;
  author: string;
  body: string;
  created: string;
  updated: string;
}

export interface IssueActivity {
  id: number;
  actor: string;
  kind: string;
  detail: unknown;
  created: string;
}

export interface IssueRelation {
  id: number;
  /** `blocks`, `blocked_by`, `relates`, `duplicates` or `duplicated_by`. */
  kind: string;
  issue: IssueSummary | null;
}

export interface IssueSummary {
  key: string;
  title: string;
  state: WorkflowState;
  priority: number;
  assignee: string | null;
  url: string;
}

export interface IssueLink {
  id: number;
  /** `commit` or `pull`. */
  kind: string;
  owner: string;
  repo: string;
  target: string;
  title: string;
  actor: string;
  /** Whether it closes the issue. */
  closes: boolean;
  created: string;
  url: string;
}

export interface IssueCommentInput {
  body: string;
}

export interface IssueRelationInput {
  kind: string;
  /** The other issue's key. */
  other: string;
}
