/* Made by scripts/graph.ts from backend/src/forge/graph/schema/pulls.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Commit } from "./code-types";
import type { PullCounts, StackedPull } from "./pull-lists-types";
import type { AutoMergeInput, Compare, FileDiff, MergeInput, NewPullInput, Pull, PullAssigneesInput, PullEditInput, PullLabelsInput } from "./pulls-types";
import type { RepoIssue } from "./repo-issues-types";

/** The pull requests, `open` (when left out), `closed` or `all`. */
export function pulls<T = RepoIssue[]>(given: { owner: string; repo: string; state?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pulls", "query pulls($owner: String!, $repo: String!, $state: String) { pulls(owner: $owner, repo: $repo, state: $state) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } key pull_request { head base merged draft merge_commit_sha } overview { checks { state total success failure pending cancelled skipped } comments review linked_issues stack { place size } } } }", given, options);
}

/** How many pull requests are open, and how many closed. */
export function pullCounts<T = PullCounts>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullCounts", "query pullCounts($owner: String!, $repo: String!) { pullCounts(owner: $owner, repo: $repo) { open closed } }", given, options);
}

/** The open pull requests stacked under and on this one, itself among them, from the lowest up. Empty for one in no stack. */
export function pullStack<T = StackedPull[]>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullStack", "query pullStack($owner: String!, $repo: String!, $number: Int!) { pullStack(owner: $owner, repo: $repo, number: $number) { number title place } }", given, options);
}

/** One pull request. */
export function pull<T = Pull>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pull", "query pull($owner: String!, $repo: String!, $number: Int!) { pull(owner: $owner, repo: $repo, number: $number) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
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
  return repos.ask("compare", "query compare($owner: String!, $repo: String!, $spec: String!) { compare(owner: $owner, repo: $repo, spec: $spec) { base { ref sha } head { ref sha } merge_base ahead_by behind_by mergeable commits { sha author { name email } date subject body } files { filename previous_filename status additions deletions binary patch too_large content_changed mode_change } template } }", given, options);
}

/** Opens a pull request. */
export function pullCreate<T = Pull>(given: { owner: string; repo: string; input: NewPullInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullCreate", "mutation pullCreate($owner: String!, $repo: String!, $input: NewPullInput!) { pullCreate(owner: $owner, repo: $repo, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Changes a pull request, closes it or opens it again. */
export function pullEdit<T = Pull>(given: { owner: string; repo: string; number: number; input: PullEditInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullEdit", "mutation pullEdit($owner: String!, $repo: String!, $number: Int!, $input: PullEditInput!) { pullEdit(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Merges a pull request. */
export function pullMerge<T = Pull>(given: { owner: string; repo: string; number: number; input: MergeInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullMerge", "mutation pullMerge($owner: String!, $repo: String!, $number: Int!, $input: MergeInput!) { pullMerge(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Has the box merge it once its checks pass and nothing is in the way. */
export function pullAutoMerge<T = Pull>(given: { owner: string; repo: string; number: number; input: AutoMergeInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullAutoMerge", "mutation pullAutoMerge($owner: String!, $repo: String!, $number: Int!, $input: AutoMergeInput!) { pullAutoMerge(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Takes that back. */
export function pullAutoMergeStop<T = Pull>(given: { owner: string; repo: string; number: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullAutoMergeStop", "mutation pullAutoMergeStop($owner: String!, $repo: String!, $number: Int!) { pullAutoMergeStop(owner: $owner, repo: $repo, number: $number) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Gives it exactly these labels. */
export function pullLabels<T = Pull>(given: { owner: string; repo: string; number: number; input: PullLabelsInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullLabels", "mutation pullLabels($owner: String!, $repo: String!, $number: Int!, $input: PullLabelsInput!) { pullLabels(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}

/** Gives it to exactly these people. */
export function pullAssignees<T = Pull>(given: { owner: string; repo: string; number: number; input: PullAssigneesInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("pullAssignees", "mutation pullAssignees($owner: String!, $repo: String!, $number: Int!, $input: PullAssigneesInput!) { pullAssignees(owner: $owner, repo: $repo, number: $number, input: $input) { number title body user { login is_bot full_name } state labels { id name color description } assignees { login is_bot full_name } created_at updated_at closed_at html_url assets { uuid name size created_at browser_download_url } pull_request { head base merged draft merge_commit_sha } merged merged_by { login is_bot full_name } merged_at merge_commit_sha head { ref sha } base { ref sha } merge_base ahead_by behind_by mergeable conflicts fast_forward reviewers { login is_bot state commit_id previous requested code_owner } worktree { id owner { login is_bot full_name } computer name head updated_at } comments review_comments changed_files can_merge permission auto_merge { user { login is_bot full_name } style delete_branch since waits_for } closes { key title closed } sha } }", given, options);
}
