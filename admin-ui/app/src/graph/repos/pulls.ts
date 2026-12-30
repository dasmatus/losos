/* Made by scripts/graph.ts from backend/src/forge/graph/schema/pulls.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Commit } from "./code-types";
import type { Compare, FileDiff, MergeInput, NewPullInput, Pull, PullEditInput } from "./pulls-types";
import type { RepoIssue } from "./repo-issues-types";

/** The pull requests, `open` (when left out), `closed` or `all`. */
export function pulls<T = RepoIssue[]>(given: { owner: string; repo: string; state?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pulls", "query pulls($owner: String!, $repo: String!, $state: String) { pulls(owner: $owner, repo: $repo, state: $state) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged merge_commit_sha } } }", given, options);
}

/** One pull request. */
export function pull<T = Pull>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pull", "query pull($owner: String!, $repo: String!, $number: Int!) { pull(owner: $owner, repo: $repo, number: $number) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission sha } }", given, options);
}

/** The commits it brings. */
export function pullCommits<T = Commit[]>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullCommits", "query pullCommits($owner: String!, $repo: String!, $number: Int!) { pullCommits(owner: $owner, repo: $repo, number: $number) { sha author { name email } date subject body } }", given, options);
}

/** The files it changes, with their patches. */
export function pullFiles<T = FileDiff[]>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullFiles", "query pullFiles($owner: String!, $repo: String!, $number: Int!) { pullFiles(owner: $owner, repo: $repo, number: $number) { filename previous_filename status additions deletions binary patch too_large content_changed mode_change } }", given, options);
}

/** What merging one branch into another would bring; `spec` is `base...head`. */
export function compare<T = Compare>(given: { owner: string; repo: string; spec: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("compare", "query compare($owner: String!, $repo: String!, $spec: String!) { compare(owner: $owner, repo: $repo, spec: $spec) { base { ref sha } head { ref sha } merge_base ahead_by behind_by mergeable commits { sha author { name email } date subject body } files { filename previous_filename status additions deletions binary patch too_large content_changed mode_change } } }", given, options);
}

/** Opens a pull request. */
export function pullCreate<T = Pull>(given: { owner: string; repo: string; input: NewPullInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullCreate", "mutation pullCreate($owner: String!, $repo: String!, $input: NewPullInput!) { pullCreate(owner: $owner, repo: $repo, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission sha } }", given, options);
}

/** Changes a pull request, closes it or opens it again. */
export function pullEdit<T = Pull>(given: { owner: string; repo: string; number: number; input: PullEditInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullEdit", "mutation pullEdit($owner: String!, $repo: String!, $number: Int!, $input: PullEditInput!) { pullEdit(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission sha } }", given, options);
}

/** Merges a pull request. */
export function pullMerge<T = Pull>(given: { owner: string; repo: string; number: number; input: MergeInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullMerge", "mutation pullMerge($owner: String!, $repo: String!, $number: Int!, $input: MergeInput!) { pullMerge(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission sha } }", given, options);
}
