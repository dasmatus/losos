/* Made by scripts/graph.ts from backend/src/forge/graph/schema/pull-lists.graphql: change that. */

export interface PullCounts {
  open: number;
  closed: number;
}

export interface PullOverview {
  /** The checks on its head commit; null when it has none. */
  checks: CheckCounts | null;
  comments: number;
  /** `changes_requested`, `approved` or `requested`; null when nobody was asked or decided. */
  review: string | null;
  /** Linked issues of the repository's own project; null for a visitor. */
  linked_issues: number | null;
  /** Null when it is in no stack. */
  stack: StackPlace | null;
}

export interface CheckCounts {
  /** `failure`, `pending`, `cancelled`, `success` or `skipped`. */
  state: string;
  total: number;
  success: number;
  failure: number;
  pending: number;
  cancelled: number;
  skipped: number;
}

export interface StackPlace {
  place: number;
  size: number;
}

export interface StackedPull {
  number: number;
  title: string;
  place: number;
}
