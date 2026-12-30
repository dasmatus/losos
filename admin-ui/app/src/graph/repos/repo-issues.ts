/* Made by scripts/graph.ts from backend/src/forge/graph/schema/repo-issues.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { RepoComment, RepoCommentInput, RepoIssue, RepoLabel } from "./repo-issues-types";

/** The issues and pull requests of a repository. `type` is `issues` or `pulls`. */
export function repoIssues<T = RepoIssue[]>(given: { owner: string; repo: string; state?: string | null; type?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoIssues", "query repoIssues($owner: String!, $repo: String!, $state: String, $type: String) { repoIssues(owner: $owner, repo: $repo, state: $state, type: $type) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } key pull_request { head base merged draft merge_commit_sha } overview { checks { state total success failure pending cancelled skipped } comments review linked_issues stack { place size } } } }", given, options);
}

/** One issue or pull request, with its files. */
export function repoIssue<T = RepoIssue>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoIssue", "query repoIssue($owner: String!, $repo: String!, $number: Int!) { repoIssue(owner: $owner, repo: $repo, number: $number) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } key pull_request { head base merged draft merge_commit_sha } overview { checks { state total success failure pending cancelled skipped } comments review linked_issues stack { place size } } } }", given, options);
}

/** What people wrote under it. */
export function repoComments<T = RepoComment[]>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoComments", "query repoComments($owner: String!, $repo: String!, $number: Int!) { repoComments(owner: $owner, repo: $repo, number: $number) { id user { login is_bot full_name } body created_at updated_at edited_at } }", given, options);
}

/** The repository's labels. */
export function repoLabels<T = RepoLabel[]>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoLabels", "query repoLabels($owner: String!, $repo: String!) { repoLabels(owner: $owner, repo: $repo) { id name color description } }", given, options);
}

/** Writes under an issue or a pull request. */
export function repoCommentCreate<T = RepoComment>(given: { owner: string; repo: string; number: number; input: RepoCommentInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoCommentCreate", "mutation repoCommentCreate($owner: String!, $repo: String!, $number: Int!, $input: RepoCommentInput!) { repoCommentCreate(owner: $owner, repo: $repo, number: $number, input: $input) { id user { login is_bot full_name } body created_at updated_at edited_at } }", given, options);
}

/** Changes a comment of one's own. */
export function repoCommentEdit<T = RepoComment>(given: { owner: string; repo: string; id: number; input: RepoCommentInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoCommentEdit", "mutation repoCommentEdit($owner: String!, $repo: String!, $id: Int!, $input: RepoCommentInput!) { repoCommentEdit(owner: $owner, repo: $repo, id: $id, input: $input) { id user { login is_bot full_name } body created_at updated_at edited_at } }", given, options);
}

/** Deletes a comment of one's own; an administrator deletes anyone's. */
export function repoCommentDelete<T = boolean>(given: { owner: string; repo: string; id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoCommentDelete", "mutation repoCommentDelete($owner: String!, $repo: String!, $id: Int!) { repoCommentDelete(owner: $owner, repo: $repo, id: $id) }", given, options);
}
