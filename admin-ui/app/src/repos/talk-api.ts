/* Writing on pull requests: changing comments, drafts, merging by itself,
 * labels and assignees (backend/src/forge/pulls/). */

import * as pulls from "@/graph/repos/pulls";
import * as issues from "@/graph/repos/repo-issues";
import * as reviews from "@/graph/repos/reviews";
import type { Issue, MergeStyle, Pull } from "./api";

/** A repository's label. */
export interface PullLabel {
  id: number;
  name: string;
  color: string;
  description: string;
}

/** Who has the box merge a pull request, how, and what it waits for. */
export interface AutoMerge {
  user: { login: string };
  style: MergeStyle;
  delete_branch: boolean;
  since: string;
  waits_for: "draft" | "conflict" | "behind" | "changes" | "checks" | null;
}

/** An issue the pull request finishes when it merges. */
export interface ClosedIssue {
  key: string;
  title: string;
  closed: boolean;
}

/** What a pull request carries besides its branches and reviews. */
export interface PullTalk {
  labels: PullLabel[];
  assignees: { login: string }[];
  auto_merge: AutoMerge | null;
  closes: ClosedIssue[];
}

/** When a comment's words were last changed, if they were. */
export interface Edited {
  edited_at?: string | null;
}

export interface NewPull {
  title: string;
  body: string;
  head: string;
  base: string;
  draft?: boolean;
}

/** What is left out stays as it is. */
export interface PullEdit {
  title?: string;
  body?: string;
  base?: string;
  state?: "open" | "closed";
  draft?: boolean;
}

/** Whether a pull request is not ready yet. */
export function isDraft(pull: Pick<Issue, "pull_request">): boolean {
  return pull.pull_request?.draft === true;
}

export const talk = {
  editComment: (owner: string, repo: string, id: number, body: string) =>
    issues.repoCommentEdit({ owner, repo, id, input: { body } }),
  deleteComment: (owner: string, repo: string, id: number) => issues.repoCommentDelete({ owner, repo, id }),
  editLine: (owner: string, repo: string, id: number, body: string) =>
    reviews.lineCommentEdit({ owner, repo, id, input: { body } }),
  deleteLine: (owner: string, repo: string, id: number) => reviews.lineCommentDelete({ owner, repo, id }),
  labels: (owner: string, repo: string, signal?: AbortSignal) => issues.repoLabels<PullLabel[]>({ owner, repo }, { signal }),
  setLabels: (owner: string, repo: string, number: number, labels: string[]) =>
    pulls.pullLabels<Pull>({ owner, repo, number, input: { labels } }),
  setAssignees: (owner: string, repo: string, number: number, assignees: string[]) =>
    pulls.pullAssignees<Pull>({ owner, repo, number, input: { assignees } }),
  startAutoMerge: (
    owner: string,
    repo: string,
    number: number,
    input: { style: MergeStyle; head_commit_id: string | null; delete_branch: boolean },
  ) => pulls.pullAutoMerge<Pull>({ owner, repo, number, input }),
  stopAutoMerge: (owner: string, repo: string, number: number) => pulls.pullAutoMergeStop<Pull>({ owner, repo, number }),
  /** An issue or a pull request by its number; `key` is its tracker name. */
  byNumber: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    issues.repoIssue<Issue & { key: string | null }>({ owner, repo, number }, { signal }),
};
