/* Made by scripts/graph.ts from backend/src/forge/graph/schema/tracker-talk.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { IssueCommentInput, IssueRelationInput, TrackerComment } from "./tracker-talk-types";

/** Writes under an issue. */
export function issueCommentCreate<T = TrackerComment>(given: { key: string; input: IssueCommentInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueCommentCreate", "mutation issueCommentCreate($key: String!, $input: IssueCommentInput!) { issueCommentCreate(key: $key, input: $input) { id author body created updated } }", given, options);
}

/** Changes a comment. */
export function issueCommentEdit<T = boolean>(given: { id: number; input: IssueCommentInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueCommentEdit", "mutation issueCommentEdit($id: Int!, $input: IssueCommentInput!) { issueCommentEdit(id: $id, input: $input) }", given, options);
}

/** Deletes a comment. */
export function issueCommentDelete<T = boolean>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueCommentDelete", "mutation issueCommentDelete($id: Int!) { issueCommentDelete(id: $id) }", given, options);
}

/** Relates an issue to another. */
export function issueRelate<T = boolean>(given: { key: string; input: IssueRelationInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueRelate", "mutation issueRelate($key: String!, $input: IssueRelationInput!) { issueRelate(key: $key, input: $input) }", given, options);
}

/** Takes a relation away. */
export function issueUnrelate<T = boolean>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueUnrelate", "mutation issueUnrelate($id: Int!) { issueUnrelate(id: $id) }", given, options);
}

/** Follows an issue. */
export function issueFollow<T = boolean>(given: { key: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueFollow", "mutation issueFollow($key: String!) { issueFollow(key: $key) }", given, options);
}

/** Stops following an issue. */
export function issueUnfollow<T = boolean>(given: { key: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueUnfollow", "mutation issueUnfollow($key: String!) { issueUnfollow(key: $key) }", given, options);
}
