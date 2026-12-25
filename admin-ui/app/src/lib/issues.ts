/* Issues of LosOS Repos's tracker for the parts of the admin page that list
 * them: the command palette and the pin picker.
 *
 * They are asked of LosOS Repos itself, as the person signed in through
 * LosOS Login, because the tracker decides who may read which project and
 * lososd holds no such list. Signed in with the spare key there is nobody
 * to ask as (401), and a box without LosOS Repos has nothing at its
 * address (404, or nginx's 405): all of them are `blocked`, which hides
 * the group. */

import { trackerIssues } from "@/graph/repos/tracker-issues";
import { GitError } from "@/repos/ask";

/** An issue of LosOS Repos's tracker. */
export interface TrackerIssue {
  key: string;
  title: string;
  /** Its workflow state's name. */
  state: string;
  closed: boolean;
}

const KEY = /^[A-Z][A-Z0-9]{1,5}-[1-9][0-9]*$/;

function record(value: unknown): Record<string, unknown> | null {
  return typeof value === "object" && value !== null && !Array.isArray(value) ? (value as Record<string, unknown>) : null;
}

function text(value: unknown): string | null {
  return typeof value === "string" && value.trim() !== "" ? value : null;
}

/** Nothing typed: the open issues given to the person, last touched first. */
export async function searchIssues(
  query: string,
  signal: AbortSignal,
): Promise<{ items: readonly TrackerIssue[] } | { blocked: "noGit" }> {
  const narrowed = query === "" ? { assignee: "me", category: "active" } : { q: query };
  let body: Record<string, unknown> | null;
  try {
    body = record(await trackerIssues<unknown>({ limit: 6, sort: "updated", ...narrowed }, { signal, sessionOnly: true }));
  } catch (error) {
    if (error instanceof GitError && [401, 403, 404, 405].includes(error.status)) return { blocked: "noGit" };
    throw error;
  }
  const items: TrackerIssue[] = [];
  for (const entry of Array.isArray(body?.["issues"]) ? (body["issues"] as unknown[]) : []) {
    const row = record(entry);
    const key = text(row?.["key"]);
    const title = text(row?.["title"]);
    if (row === null || key === null || title === null || !KEY.test(key)) continue;
    const state = record(row["state"]) ?? {};
    const category = state["category"];
    items.push({ key, title, state: text(state["name"]) ?? "", closed: category === "done" || category === "canceled" });
  }
  return { items };
}

/** An issue in LosOS Repos's tracker. */
export function issueHref(issue: { key: string }): string {
  return `/repos/issues/${encodeURIComponent(issue.key)}`;
}
