/* Made by scripts/graph.ts from backend/src/forge/graph/schema/reviews.graphql: change that. */

import type { Login } from "./accounts-types";

export interface Review {
  id: number;
  user: Login;
  /** `approved`, `changes_requested` or `commented`. */
  state: string;
  body: string;
  commit_id: string;
  submitted_at: string;
}

export interface LineComment {
  id: number;
  review_id: number | null;
  in_reply_to: number | null;
  user: Login;
  path: string;
  line: number;
  /** `old` or `new`. */
  side: string;
  commit_id: string;
  body: string;
  resolved: boolean;
  resolved_by: Login | null;
  created_at: string;
  /** When its words were last changed. */
  edited_at: string | null;
}

export interface Reviewer {
  login: string;
  is_bot: boolean;
  /** A review's state, or `requested` until it is answered. */
  state: string;
  commit_id: string | null;
  previous: string | null;
  requested: boolean;
  /** Whether `CODEOWNERS` names them for a file it changes. */
  code_owner: boolean;
}

export interface AiReviewSetting {
  enabled: boolean;
  available: boolean;
  model: string | null;
  reviewer: Login;
  canChange: boolean;
}

export interface AiReview {
  enabled: boolean;
  available: boolean;
  /** `unavailable`, `off`, `idle`, `queued`, `reviewing`, `done` or `failed`. */
  state: string;
  reason: string | null;
  head: string | null;
  filesDone: number;
  filesTotal: number;
  comments: number;
  /** The reviews the box does first. */
  ahead: number;
  reviewId: number | null;
  error: string | null;
  started: string | null;
  finished: string | null;
}

export interface NewReviewInput {
  /** `APPROVE`, `REQUEST_CHANGES` or `COMMENT`. */
  event: string;
  body?: string | null;
  commit_id?: string | null;
  comments?: NewLineInput[] | null;
}

export interface NewLineInput {
  path: string;
  line: number;
  side?: string | null;
  body: string;
}

export interface ReplyInput {
  in_reply_to: number;
  body: string;
}

export interface ResolveInput {
  resolved: boolean;
}

export interface ReviewersInput {
  reviewers: string[];
}

export interface AiReviewInput {
  enabled: boolean;
}
