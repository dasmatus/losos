/* Made by scripts/graph.ts from backend/src/forge/graph/schema/code.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Branch, CheckInput, Checks, Commit, CommitPage, Contents, RestoreInput, Worktree, WorktreeInput } from "./code-types";

/** The branches, the default one first. */
export function branches<T = Branch[]>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("branches", "query branches($owner: String!, $repo: String!) { branches(owner: $owner, repo: $repo) { name default commit { sha subject date author } } }", given, options);
}

/** The top folder at `ref`, or on the default branch. */
export function rootFolder<T = Contents>(given: { owner: string; repo: string; ref?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("rootFolder", "query rootFolder($owner: String!, $repo: String!, $ref: String) { rootFolder(owner: $owner, repo: $repo, ref: $ref) { type path commit entries { name path type sha size } name sha size binary truncated text content } }", given, options);
}

/** The folder or the file at `path`. */
export function contents<T = Contents>(given: { owner: string; repo: string; path: string; ref?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("contents", "query contents($owner: String!, $repo: String!, $path: String!, $ref: String) { contents(owner: $owner, repo: $repo, path: $path, ref: $ref) { type path commit entries { name path type sha size } name sha size binary truncated text content } }", given, options);
}

/** The README of the top folder. */
export function readme<T = Contents>(given: { owner: string; repo: string; ref?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("readme", "query readme($owner: String!, $repo: String!, $ref: String) { readme(owner: $owner, repo: $repo, ref: $ref) { type path commit entries { name path type sha size } name sha size binary truncated text content } }", given, options);
}

/** The commits up to `sha`, a branch or a commit, newest first. */
export function commits<T = Commit[]>(given: { owner: string; repo: string; sha?: string | null; limit?: number | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("commits", "query commits($owner: String!, $repo: String!, $sha: String, $limit: Int) { commits(owner: $owner, repo: $repo, sha: $sha, limit: $limit) { sha author { name email } date subject body } }", given, options);
}

/** One commit and what it changes; `sha` may be the start of its id. `ref` is the branch it was opened from. */
export function commit<T = CommitPage>(given: { owner: string; repo: string; sha: string; ref?: string | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("commit", "query commit($owner: String!, $repo: String!, $sha: String!, $ref: String) { commit(owner: $owner, repo: $repo, sha: $sha, ref: $ref) { sha author { name email } date subject body parents files { filename previous_filename status additions deletions binary patch too_large content_changed mode_change } branch { name sha ahead_by } } }", given, options);
}

/** Every check on a commit. */
export function checks<T = Checks>(given: { owner: string; repo: string; sha: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("checks", "query checks($owner: String!, $repo: String!, $sha: String!) { checks(owner: $owner, repo: $repo, sha: $sha) { state statuses { context state description targetUrl creator created updated } } }", given, options);
}

/** The worktrees people marked in the repository. */
export function worktrees<T = Worktree[]>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("worktrees", "query worktrees($owner: String!, $repo: String!) { worktrees(owner: $owner, repo: $repo) { id owner { login is_bot full_name } computer name branch head branch_exists behind_branch updated_at } }", given, options);
}

/** Takes a branch back to how it was at one of its commits, with a new commit on top. */
export function commitRestore<T = Commit>(given: { owner: string; repo: string; sha: string; input: RestoreInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("commitRestore", "mutation commitRestore($owner: String!, $repo: String!, $sha: String!, $input: RestoreInput!) { commitRestore(owner: $owner, repo: $repo, sha: $sha, input: $input) { sha author { name email } date subject body } }", given, options);
}

/** Sets a check on a commit. */
export function checkSet<T = Checks>(given: { owner: string; repo: string; sha: string; input: CheckInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("checkSet", "mutation checkSet($owner: String!, $repo: String!, $sha: String!, $input: CheckInput!) { checkSet(owner: $owner, repo: $repo, sha: $sha, input: $input) { state statuses { context state description targetUrl creator created updated } } }", given, options);
}

/** Marks a branch as the worktree of one of the caller's computers. */
export function worktreeMark<T = Worktree>(given: { owner: string; repo: string; input: WorktreeInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("worktreeMark", "mutation worktreeMark($owner: String!, $repo: String!, $input: WorktreeInput!) { worktreeMark(owner: $owner, repo: $repo, input: $input) { id owner { login is_bot full_name } computer name branch head branch_exists behind_branch updated_at } }", given, options);
}

/** Forgets a worktree's mark; the branch stays. */
export function worktreeForget<T = boolean>(given: { owner: string; repo: string; id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("worktreeForget", "mutation worktreeForget($owner: String!, $repo: String!, $id: Int!) { worktreeForget(owner: $owner, repo: $repo, id: $id) }", given, options);
}
