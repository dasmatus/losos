import type { WordsActions } from "../pull/words";
import type { LineComment, NewLine } from "../api";
import { anchor, anchorKey, type Row } from "./rows";

/* The line comments of a pull request, and what the diff may do with them. */

/** A thread: a comment on a line and the replies to it. */
export interface Thread {
  root: LineComment;
  replies: LineComment[];
}

export function threads(comments: readonly LineComment[]): Thread[] {
  const roots = comments.filter((c) => c.in_reply_to === null);
  return roots.map((root) => ({
    root,
    replies: comments.filter((c) => c.in_reply_to === root.id).sort((a, b) => a.id - b.id),
  }));
}

export interface ReviewHooks {
  /** Threads already on the pull request. */
  threads: readonly Thread[];
  /** Line comments of the review being written, not yet sent. */
  pending: readonly NewLine[];
  addPending: (c: NewLine) => void;
  dropPending: (index: number) => void;
  /** One comment sent at once, as a review of just that comment. */
  commentNow: (c: NewLine) => Promise<void>;
  reply: (to: number, body: string) => Promise<void>;
  resolve: (id: number, resolved: boolean) => Promise<void>;
  /** Changing or deleting a comment, for those who may. */
  words?: (comment: LineComment) => WordsActions;
  /** May the person write here at all. */
  canComment: boolean;
}

/** What is said about one line: threads, and comments not yet sent with
 *  their place among the waiting ones. */
export interface Said {
  threads: Thread[];
  pending: { comment: NewLine; index: number }[];
}

/** The threads and waiting comments of one file by the line they are on
 *  (`anchorKey`), and the threads on lines the diff no longer shows. */
export function talkOf(path: string, rows: readonly Row[], review: ReviewHooks | undefined): { lines: Map<string, Said>; outdated: Thread[] } {
  const lines = new Map<string, Said>();
  const outdated: Thread[] = [];
  const shown = new Set(rows.map(anchor).flatMap((at) => (at === null ? [] : [anchorKey(at)])));
  const on = (key: string): Said => {
    const said = lines.get(key) ?? { threads: [], pending: [] };
    lines.set(key, said);
    return said;
  };
  for (const thread of review?.threads ?? []) {
    if (thread.root.path !== path) continue;
    const key = anchorKey(thread.root);
    if (shown.has(key)) on(key).threads.push(thread);
    else outdated.push(thread);
  }
  (review?.pending ?? []).forEach((comment, index) => {
    if (comment.path === path) on(anchorKey(comment)).pending.push({ comment, index });
  });
  return { lines, outdated };
}

/** The address of a comment on the page, `#comment-12`. */
export function commentHash(id: number): string {
  return `comment-${id}`;
}

/** The thread an address points into, by its first comment or a reply. */
export function threadAt(hash: string, all: readonly Thread[]): Thread | undefined {
  const id = Number(/^#comment-(\d+)$/u.exec(hash)?.[1] ?? Number.NaN);
  return all.find(({ root, replies }) => root.id === id || replies.some((reply) => reply.id === id));
}
