/* The web app's half of LosOS Repos's GraphQL API, /repos/api/graphql
 * (backend/src/forge/graph/schema/).
 *
 * nginx signs the person in with LosOS Login before the page loads and
 * names them to LosOS Repos on every call, so a call carries no token: the
 * browser's session cookie does it. A call that comes back 401 means the
 * session ran out; the page then says so and offers to sign in again. */

import * as accounts from "@/graph/repos/accounts";
import * as code from "@/graph/repos/code";
import * as pulls from "@/graph/repos/pulls";
import * as issues from "@/graph/repos/repo-issues";
import * as repos from "@/graph/repos/repos";
import * as reviews from "@/graph/repos/reviews";
import * as wikis from "@/graph/repos/wiki";
import { dropChatToken, GitError, keepChatToken } from "./ask";
export { chatToken, dropChatToken, GitError, whenSignedOut } from "./ask";

export interface User {
  id: number;
  login: string;
  full_name: string;
  email: string;
  is_admin: boolean;
  is_bot: boolean;
  /** Someone of another box, signed in with their chat address
   *  (`@eva:kitchenbox.local`); null for the people of this one. */
  matrix_id?: string | null;
}

export type Permission = "none" | "read" | "write" | "admin";

/** Who may read: one shared vocabulary across Git, Wiki and Tag. Git's
 *  own callers keep importing it from here; the definition lives in the
 *  common API types beside Tag's. */
import type { Visibility } from "@/lib/api";
export type { Visibility };

export interface Repo {
  id: number;
  owner: { login: string };
  name: string;
  full_name: string;
  description: string;
  private: boolean;
  visibility: Visibility;
  default_branch: string;
  empty: boolean;
  fork: boolean;
  clone_url: string;
  created: string;
  updated: string;
  permissions: { admin: boolean; push: boolean; pull: boolean };
  /** The repository's room in LosOS Chat, when its owner made one. */
  chat_room?: string | null;
  chat_via?: string | null;
}

export interface Branch {
  name: string;
  default: boolean;
  commit: { sha: string; subject: string | null; date: string | null; author: string | null };
}

export interface Commit {
  sha: string;
  author: { name: string; email: string };
  date: string;
  subject: string;
  body: string;
}

export interface TreeEntry {
  name: string;
  path: string;
  type: "dir" | "file" | "symlink" | "submodule";
  sha: string;
  size: number | null;
}

export interface Dir {
  type: "dir";
  path: string;
  commit: string | null;
  entries: TreeEntry[];
}

export interface File {
  type: "file" | "symlink";
  name: string;
  path: string;
  sha: string;
  commit: string;
  size: number;
  binary: boolean;
  truncated: boolean;
  text: string | null;
}

export interface Login {
  login: string;
  /** Set on review and line comment authors: LosOS Reviewer, the box's bot,
   * with its name. */
  is_bot?: boolean | null;
  full_name?: string | null;
}

export interface Issue {
  number: number;
  title: string;
  body: string;
  user: Login;
  state: "open" | "closed";
  created_at: string;
  updated_at: string;
  closed_at: string | null;
  html_url: string;
  pull_request?: { head: string | null; base: string | null; merged: boolean; merge_commit_sha: string | null } | null;
}

export type ReviewState = "approved" | "changes_requested" | "commented";

export interface Reviewer {
  login: string;
  /** `requested` while they have been asked and not answered since. */
  state: ReviewState | "requested";
  requested: boolean;
  is_bot?: boolean;
  commit_id?: string | null;
  previous?: ReviewState | null;
}

export interface Worktree {
  id: number;
  owner: Login;
  computer: string;
  name: string;
  branch?: string;
  head: string;
  branch_exists?: boolean;
  behind_branch?: boolean;
  updated_at: string;
}

export interface Pull extends Issue {
  merged: boolean;
  merged_by: Login | null;
  merged_at: string | null;
  merge_commit_sha: string | null;
  head: { ref: string; sha: string | null };
  base: { ref: string; sha: string | null };
  merge_base: string | null;
  ahead_by: number;
  behind_by: number;
  mergeable: boolean;
  conflicts: string[];
  fast_forward: boolean;
  reviewers: Reviewer[];
  worktree: Worktree | null;
  comments: number;
  review_comments: number;
  can_merge: boolean;
  permission: Permission;
}

export interface Comment {
  id: number;
  user: Login;
  body: string;
  created_at: string;
  updated_at: string;
}

export interface Review {
  id: number;
  user: Login;
  state: ReviewState;
  body: string;
  commit_id: string;
  submitted_at: string;
}

export type Side = "old" | "new";

export interface LineComment {
  id: number;
  review_id: number | null;
  in_reply_to: number | null;
  user: Login;
  path: string;
  line: number;
  side: Side;
  commit_id: string;
  body: string;
  resolved: boolean;
  resolved_by: Login | null;
  created_at: string;
}

export interface FileDiff {
  filename: string;
  previous_filename: string | null;
  status: "added" | "modified" | "deleted" | "renamed" | "copied" | "changed";
  additions: number;
  deletions: number;
  binary: boolean;
  patch: string | null;
  too_large: boolean;
}

export interface Compare {
  base: { ref: string; sha: string };
  head: { ref: string; sha: string };
  merge_base: string | null;
  ahead_by: number;
  behind_by: number;
  mergeable: boolean;
  commits: Commit[];
  files: FileDiff[];
}

export type CheckState = "pending" | "success" | "failure" | "error";

export interface Checks {
  state: CheckState;
  statuses: {
    context: string;
    state: CheckState;
    description: string;
    targetUrl: string | null;
    creator: string;
    created: string;
    updated: string;
  }[];
}

/** The AI reviewer's progress on a pull request, where the box runs one. */
export interface AiReview {
  state: "unavailable" | "off" | "idle" | "queued" | "reviewing" | "done" | "failed";
  filesDone: number;
  filesTotal: number;
  ahead: number;
  error?: string | null;
}

/** Whether a repository asks the AI reviewer (its own thread's API). */
export interface AiReviewSetting {
  enabled: boolean;
  available: boolean;
  /** The box's code model, while Build with AI is on. */
  model?: string | null;
  reviewer: { login: string; full_name: string };
  canChange?: boolean;
}

export type MergeStyle = "merge" | "squash" | "fast-forward";

export interface NewLine {
  path: string;
  line: number;
  side: Side;
  body: string;
}

export type ReviewEvent = "APPROVE" | "REQUEST_CHANGES" | "COMMENT";

/** What has no GraphQL field: signing in from another box, and pictures. */
const BASE = "/repos/api/v1";

/** Trade the chat server's word for a LosOS Repos token, and keep it. */
export async function matrixSignIn(accessToken: string, server: string, displayName: string): Promise<User> {
  dropChatToken();
  const res = await fetch(`${BASE}/matrix/session`, {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ access_token: accessToken, matrix_server_name: server, display_name: displayName }),
  });
  const data = (await res.json().catch(() => ({}))) as { token?: string; message?: string };
  if (!res.ok || typeof data.token !== "string") throw new GitError(res.status, data.message ?? res.statusText);
  try {
    keepChatToken(data.token);
  } catch {
    throw new GitError(0, "storage");
  }
  return git.me();
}

/** `@eva:kitchenbox.local` or `eva@kitchenbox.local` → the server, or null. */
export function chatServerOf(address: string): string | null {
  const a = address.trim();
  const server = a.startsWith("@") ? a.slice(a.indexOf(":") + 1) : a.includes("@") ? a.slice(a.indexOf("@") + 1) : "";
  if (a.startsWith("@") && a.indexOf(":") < 2) return null;
  return /^[a-z0-9]([a-z0-9-]*[a-z0-9])?(\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)*(:[0-9]{1,5})?$/i.test(server) ? server.toLowerCase() : null;
}

/** The person's chat address for a login: someone of another box is
 *  `@name:server`; null for the people of this one. */
export function remoteAddress(login: string): string | null {
  const at = login.indexOf("@");
  return at > 0 ? `@${login.slice(0, at)}:${login.slice(at + 1)}` : null;
}

export interface WikiChange {
  sha: string;
  date: string;
  author: string;
  subject: string;
}

/** A repository's wiki (backend/src/forge/wiki.rs): its pages, and the
 *  address to clone it at (`<repo>.wiki.git`). */
export interface Wiki {
  exists: boolean;
  writable: boolean;
  clone_url: string;
  branch: string;
  home: string | null;
  updated: WikiChange | null;
  pages: { name: string; title: string; path: string; size: number }[];
}

export interface WikiPage {
  name: string;
  title: string;
  path: string;
  /** The page's blob, to save over it and nothing newer. */
  sha: string;
  commit: string;
  text: string;
  updated: WikiChange | null;
  /** Its changes, newest first. */
  history: WikiChange[];
  /** The `_Sidebar` and `_Footer` around it, and the pages they are, whose
   *  folders their links start from. */
  sidebar: string | null;
  sidebar_page: string | null;
  footer: string | null;
  footer_page: string | null;
}

/** A space as the directory lists it. */
export interface WikiSpace {
  owner: string;
  repo: string;
  full_name: string;
  description: string;
  visibility: Visibility;
  writable: boolean;
  pages: number;
  home: string | null;
  updated: WikiChange | null;
  /** The published site, `/wiki/<owner>/<repo>`. */
  html_url: string;
}

/** A page whose title holds the words, or one line of one that does. */
export interface WikiHit {
  owner: string;
  repo: string;
  page: string;
  title: string;
  line: number | null;
  text: string | null;
  html_url: string;
}

const e = encodeURIComponent;

export const git = {
  /** A picture kept in a wiki, for an <img> on its pages. */
  wikiFile: (o: string, r: string, file: string) =>
    `${BASE}/repos/${e(o)}/${e(r)}/wiki/raw/${file.split("/").map(e).join("/")}`,
  wiki: (owner: string, repo: string, signal?: AbortSignal) => wikis.wiki<Wiki>({ owner, repo }, { signal }),
  wikiPage: (owner: string, repo: string, page: string, signal?: AbortSignal) =>
    wikis.wikiPage<WikiPage>({ owner, repo, page }, { signal }),
  /** `sha` is the page as it was opened, or null for a new page. */
  saveWikiPage: (owner: string, repo: string, page: string, text: string, sha: string | null, message: string) =>
    wikis.wikiPageSave<WikiPage>({ owner, repo, page, input: { text, sha, message: message === "" ? null : message } }),
  deleteWikiPage: (owner: string, repo: string, page: string, sha: string) =>
    wikis.wikiPageDelete({ owner, repo, page, sha }),
  wikiSearch: (owner: string, repo: string, q: string, signal?: AbortSignal) =>
    wikis.wikiSearch<{ hits: WikiHit[] }>({ owner, repo, q }, { signal }).then((found) => found.hits),
  /** Every space the caller may read, and with `q` the pages that hold it. */
  wikis: (q: string, signal?: AbortSignal) =>
    wikis.wikis<{ wikis: WikiSpace[]; hits: WikiHit[] }>(q === "" ? {} : { q }, { signal }),
  me: (signal?: AbortSignal) => accounts.me<User>({ signal }),
  repos: (signal?: AbortSignal) => repos.myRepos<Repo[]>({ signal }),
  /** What a visitor may read: the public repositories. */
  publicRepos: (signal?: AbortSignal) =>
    repos.repoSearch<{ data: Repo[] }>({ limit: 200 }, { signal }).then((found) => found.data),
  createRepo: (name: string, description: string, visibility: Visibility) =>
    repos.repoCreate<Repo>({ input: { name, description, visibility, auto_init: true } }),
  repo: (owner: string, repo: string, signal?: AbortSignal) => repos.repo<Repo>({ owner, repo }, { signal }),
  editRepo: (
    owner: string,
    repo: string,
    input: { name?: string; description?: string; visibility?: Visibility; default_branch?: string; chat_room?: string },
  ) => repos.repoEdit<Repo>({ owner, repo, input }),
  collaborators: (owner: string, repo: string, signal?: AbortSignal) =>
    repos.collaborators<(User & { permission: Permission })[]>({ owner, repo }, { signal }),
  branches: (owner: string, repo: string, signal?: AbortSignal) => code.branches<Branch[]>({ owner, repo }, { signal }),
  contents: (owner: string, repo: string, path: string, ref: string, signal?: AbortSignal) =>
    path === ""
      ? code.rootFolder<Dir | File>({ owner, repo, ref }, { signal })
      : code.contents<Dir | File>({ owner, repo, path, ref }, { signal }),
  readme: (owner: string, repo: string, ref: string, signal?: AbortSignal) =>
    code.readme<File>({ owner, repo, ref }, { signal }),
  commits: (owner: string, repo: string, sha: string, signal?: AbortSignal) =>
    code.commits<Commit[]>({ owner, repo, sha, limit: 50 }, { signal }),
  worktrees: (owner: string, repo: string, signal?: AbortSignal) => code.worktrees<Worktree[]>({ owner, repo }, { signal }),
  forgetWorktree: (owner: string, repo: string, id: number) => code.worktreeForget({ owner, repo, id }),
  pulls: (owner: string, repo: string, state: "open" | "closed" | "all", signal?: AbortSignal) =>
    pulls.pulls<Issue[]>({ owner, repo, state }, { signal }),
  pull: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    pulls.pull<Pull>({ owner, repo, number }, { signal }),
  createPull: (owner: string, repo: string, input: { title: string; body: string; head: string; base: string }) =>
    pulls.pullCreate<Pull>({ owner, repo, input }),
  editPull: (
    owner: string,
    repo: string,
    number: number,
    input: { title?: string; body?: string; state?: "open" | "closed" },
  ) => pulls.pullEdit<Pull>({ owner, repo, number, input }),
  pullCommits: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    pulls.pullCommits<Commit[]>({ owner, repo, number }, { signal }),
  pullFiles: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    pulls.pullFiles<FileDiff[]>({ owner, repo, number }, { signal }),
  comments: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    issues.repoComments<Comment[]>({ owner, repo, number }, { signal }),
  comment: (owner: string, repo: string, number: number, body: string) =>
    issues.repoCommentCreate<Comment>({ owner, repo, number, input: { body } }),
  reviews: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    reviews.reviews<Review[]>({ owner, repo, number }, { signal }),
  review: (
    owner: string,
    repo: string,
    number: number,
    input: { event: ReviewEvent; body: string; commit_id: string | null; comments: NewLine[] },
  ) => reviews.reviewCreate<Review>({ owner, repo, number, input }),
  lineComments: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    reviews.lineComments<LineComment[]>({ owner, repo, number }, { signal }),
  reply: (owner: string, repo: string, number: number, inReplyTo: number, body: string) =>
    reviews.lineCommentReply<LineComment>({ owner, repo, number, input: { in_reply_to: inReplyTo, body } }),
  resolve: (owner: string, repo: string, id: number, resolved: boolean) =>
    reviews.lineCommentResolve<LineComment>({ owner, repo, id, input: { resolved } }),
  requestReviewers: (owner: string, repo: string, number: number, reviewers: string[]) =>
    reviews.reviewersRequest<Pull>({ owner, repo, number, input: { reviewers } }),
  dropReviewer: (owner: string, repo: string, number: number, login: string) =>
    reviews.reviewerDrop<Pull>({ owner, repo, number, login }),
  merge: (
    owner: string,
    repo: string,
    number: number,
    input: { style: MergeStyle; message?: string; head_commit_id: string | null; delete_branch: boolean },
  ) => pulls.pullMerge<Pull>({ owner, repo, number, input }),
  compare: (owner: string, repo: string, base: string, head: string, signal?: AbortSignal) =>
    pulls.compare<Compare>({ owner, repo, spec: `${base}...${head}` }, { signal }),
  checks: (owner: string, repo: string, sha: string, signal?: AbortSignal) =>
    code.checks<Checks>({ owner, repo, sha }, { signal }),
  aiReviewSetting: (owner: string, repo: string, signal?: AbortSignal) =>
    reviews.aiReviewSetting<AiReviewSetting>({ owner, repo }, { signal }),
  setAiReview: (owner: string, repo: string, enabled: boolean) =>
    reviews.aiReviewSet<AiReviewSetting>({ owner, repo, input: { enabled } }),
  aiReview: (owner: string, repo: string, number: number, signal?: AbortSignal) =>
    reviews.aiReview<AiReview>({ owner, repo, number }, { signal }),
};

/* LosOS Chat, from lososd (backend/src/repos_rooms.rs): whether the box runs
 * it, and a repository's room, made by its administrator. */

export async function chatRunsHere(signal?: AbortSignal): Promise<boolean> {
  try {
    const res = await fetch("/api/chat", { credentials: "same-origin", signal });
    if (!res.ok) return false;
    const view = (await res.json()) as { available?: boolean };
    return view.available === true;
  } catch {
    return false;
  }
}

export async function makeChatRoom(owner: string, repo: string): Promise<string> {
  const res = await fetch("/api/chat/git-room", {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ owner, repo }),
  });
  const data = (await res.json().catch(() => ({}))) as { room?: string; error?: string };
  if (!res.ok || typeof data.room !== "string") throw new GitError(res.status, data.error ?? res.statusText);
  return data.room;
}

/** Where a room opens: this box's chat, or, for someone of another box, their
 *  own, which joins it over the server the repository names. */
export function roomLink(room: string, via: string | null | undefined, me: User | null): string {
  const query = `?join=${encodeURIComponent(room)}${via ? `&via=${encodeURIComponent(via)}` : ""}`;
  const home = me?.matrix_id ? me.matrix_id.slice(me.matrix_id.indexOf(":") + 1) : null;
  return home !== null ? `https://${home}/chat/${query}` : `/chat/${query}`;
}
