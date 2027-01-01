/* Made by scripts/graph.ts from backend/src/forge/graph/schema/reviews.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Pull } from "./pulls-types";
import type { RepoCommentInput } from "./repo-issues-types";
import type { AiReview, AiReviewInput, AiReviewSetting, LineComment, NewReviewInput, ReplyInput, ResolveInput, Review, ReviewersInput } from "./reviews-types";

/** The reviews of a pull request, oldest first. */
export function reviews<T = Review[]>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("reviews", "query reviews($owner: String!, $repo: String!, $number: Int!) { reviews(owner: $owner, repo: $repo, number: $number) { id user { login is_bot full_name } state body commit_id submitted_at } }", given, options);
}

/** The comments on its lines. */
export function lineComments<T = LineComment[]>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("lineComments", "query lineComments($owner: String!, $repo: String!, $number: Int!) { lineComments(owner: $owner, repo: $repo, number: $number) { id review_id in_reply_to user { login is_bot full_name } path line side commit_id body resolved resolved_by { login is_bot full_name } created_at edited_at } }", given, options);
}

/** Whether LosOS Reviewer reads the repository's pull requests. */
export function aiReviewSetting<T = AiReviewSetting>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("aiReviewSetting", "query aiReviewSetting($owner: String!, $repo: String!) { aiReviewSetting(owner: $owner, repo: $repo) { enabled available model reviewer { login is_bot full_name } canChange } }", given, options);
}

/** How far LosOS Reviewer is with a pull request. */
export function aiReview<T = AiReview>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("aiReview", "query aiReview($owner: String!, $repo: String!, $number: Int!) { aiReview(owner: $owner, repo: $repo, number: $number) { enabled available state reason head filesDone filesTotal comments ahead reviewId error started finished } }", given, options);
}

/** Gives a review, with its line comments. */
export function reviewCreate<T = Review>(given: { owner: string; repo: string; number: number; input: NewReviewInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("reviewCreate", "mutation reviewCreate($owner: String!, $repo: String!, $number: Int!, $input: NewReviewInput!) { reviewCreate(owner: $owner, repo: $repo, number: $number, input: $input) { id user { login is_bot full_name } state body commit_id submitted_at } }", given, options);
}

/** Answers a line comment. */
export function lineCommentReply<T = LineComment>(given: { owner: string; repo: string; number: number; input: ReplyInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("lineCommentReply", "mutation lineCommentReply($owner: String!, $repo: String!, $number: Int!, $input: ReplyInput!) { lineCommentReply(owner: $owner, repo: $repo, number: $number, input: $input) { id review_id in_reply_to user { login is_bot full_name } path line side commit_id body resolved resolved_by { login is_bot full_name } created_at edited_at } }", given, options);
}

/** Marks a line comment's thread as resolved, or not. */
export function lineCommentResolve<T = LineComment>(given: { owner: string; repo: string; id: number; input: ResolveInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("lineCommentResolve", "mutation lineCommentResolve($owner: String!, $repo: String!, $id: Int!, $input: ResolveInput!) { lineCommentResolve(owner: $owner, repo: $repo, id: $id, input: $input) { id review_id in_reply_to user { login is_bot full_name } path line side commit_id body resolved resolved_by { login is_bot full_name } created_at edited_at } }", given, options);
}

/** Changes a line comment of one's own. */
export function lineCommentEdit<T = LineComment>(given: { owner: string; repo: string; id: number; input: RepoCommentInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("lineCommentEdit", "mutation lineCommentEdit($owner: String!, $repo: String!, $id: Int!, $input: RepoCommentInput!) { lineCommentEdit(owner: $owner, repo: $repo, id: $id, input: $input) { id review_id in_reply_to user { login is_bot full_name } path line side commit_id body resolved resolved_by { login is_bot full_name } created_at edited_at } }", given, options);
}

/** Deletes a line comment of one's own; an administrator deletes anyone's. */
export function lineCommentDelete<T = boolean>(given: { owner: string; repo: string; id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("lineCommentDelete", "mutation lineCommentDelete($owner: String!, $repo: String!, $id: Int!) { lineCommentDelete(owner: $owner, repo: $repo, id: $id) }", given, options);
}

/** Asks people for a review. */
export function reviewersRequest<T = Pull>(given: { owner: string; repo: string; number: number; input: ReviewersInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("reviewersRequest", "mutation reviewersRequest($owner: String!, $repo: String!, $number: Int!, $input: ReviewersInput!) { reviewersRequest(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Takes back what was asked of a reviewer. */
export function reviewerDrop<T = Pull>(given: { owner: string; repo: string; number: number; login: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("reviewerDrop", "mutation reviewerDrop($owner: String!, $repo: String!, $number: Int!, $login: String!) { reviewerDrop(owner: $owner, repo: $repo, number: $number, login: $login) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Turns LosOS Reviewer on or off for the repository. */
export function aiReviewSet<T = AiReviewSetting>(given: { owner: string; repo: string; input: AiReviewInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("aiReviewSet", "mutation aiReviewSet($owner: String!, $repo: String!, $input: AiReviewInput!) { aiReviewSet(owner: $owner, repo: $repo, input: $input) { enabled available model reviewer { login is_bot full_name } canChange } }", given, options);
}
