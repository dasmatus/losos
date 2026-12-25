/* `<Issue>` and `<Board>` in a document: the props a file holds and the
 * filter LosOS Repos's tracker takes (backend/forge-core/src/tracker/filter),
 * both ways. losos-mdx writes the same links without script
 * (backend/mdx/src/tracker.rs); the page draws them live. */

import type { Filter } from "@/repos/tracker/api";

/** A `<Board>`'s props as the file has them: every list comma separated,
 *  "" for one left out. */
export interface BoardProps {
  project: string;
  state: string;
  assignee: string;
  label: string;
  q: string;
  layout: string;
  title: string;
  limit: string;
}

/** What the picker chose, as lists. */
export interface BoardChoice {
  projects: string[];
  states: string[];
  assignees: string[];
  labels: string[];
  q: string;
  layout: "list" | "board";
  title: string;
}

/** The words `state` takes, each a list of the tracker's categories. */
export function stateWords(): Record<string, string[]> {
  return {
    open: ["active"],
    closed: ["done", "canceled"],
    backlog: ["backlog"],
    unstarted: ["unstarted"],
    started: ["started"],
    done: ["done"],
    canceled: ["canceled"],
  };
}

function list(value: string): string[] {
  return value
    .split(",")
    .map((v) => v.trim())
    .filter((v) => v !== "");
}

/** A project's key as the tracker writes it, or null. */
export function projectKey(value: string): string | null {
  const k = value.trim().toUpperCase();
  return /^[A-Z][A-Z0-9]{1,5}$/.test(k) ? k : null;
}

/** An issue's key (`LOS-12`), or null when `value` is not one. */
export function issueKey(value: string): string | null {
  const m = /^\s*([A-Za-z][A-Za-z0-9]{1,5})-(\d{1,9})\s*$/.exec(value);
  if (m === null || /^0+$/.test(m[2]!)) return null;
  return `${m[1]!.toUpperCase()}-${m[2]!}`;
}

/** The most a board shows when its file does not say. */
export function defaultLimit(): number {
  return 50;
}

/** The tracker's filter for a board's props. Words it does not know are
 *  left out, never sent. */
export function boardFilter(p: Partial<BoardProps>): Filter & { limit: number } {
  const f: Filter & { limit: number } = { limit: defaultLimit() };
  const projects = list(p.project ?? "").map(projectKey).filter((k): k is string => k !== null);
  if (projects.length > 0) f.project = projects;
  const words = stateWords();
  const categories = [...new Set(list(p.state ?? "").flatMap((w) => words[w] ?? []))];
  if (categories.length > 0) f.category = categories;
  const assignees = list(p.assignee ?? "");
  if (assignees.length > 0) f.assignee = assignees;
  const labels = list(p.label ?? "");
  if (labels.length > 0) f.label = labels;
  const q = (p.q ?? "").trim();
  if (q !== "") f.q = q;
  const limit = Number(p.limit ?? "");
  if (Number.isInteger(limit) && limit >= 1 && limit <= 1000) f.limit = limit;
  return f;
}

/** The props the picker's choice is written as. */
export function boardProps(c: BoardChoice): BoardProps {
  const words = stateWords();
  return {
    project: c.projects.map(projectKey).filter((k): k is string => k !== null).join(","),
    state: c.states.filter((s) => s in words).join(","),
    assignee: c.assignees.join(","),
    label: c.labels.join(","),
    q: c.q.trim(),
    layout: c.layout === "board" ? "board" : "",
    title: c.title.trim(),
    limit: "",
  };
}

/** The picker's choice for a board already in the document. */
export function boardChoice(p: Partial<BoardProps>): BoardChoice {
  return {
    projects: list(p.project ?? "").map(projectKey).filter((k): k is string => k !== null),
    states: list(p.state ?? "").filter((s) => s in stateWords()),
    assignees: list(p.assignee ?? ""),
    labels: list(p.label ?? ""),
    q: p.q ?? "",
    layout: p.layout === "board" ? "board" : "list",
    title: p.title ?? "",
  };
}

/** Where the board's issues are in LosOS Repos, as losos-mdx links them. */
export function boardHref(p: Partial<BoardProps>): string {
  const f = boardFilter(p);
  const q = new URLSearchParams();
  const one = f.project?.length === 1 ? f.project[0] : undefined;
  if (one === undefined && f.project !== undefined) q.set("project", f.project.join(","));
  if (f.category) q.set("category", f.category.join(","));
  if (f.assignee) q.set("assignee", f.assignee.join(","));
  if (f.label) q.set("label", f.label.join(","));
  if (f.q) q.set("q", f.q);
  if (p.layout === "board") q.set("layout", "board");
  const s = q.toString().replace(/%2C/g, ",");
  return `/repos/issues/${one === undefined ? "all" : `p/${one}`}${s === "" ? "" : `?${s}`}`;
}

/** A board's props read off losos-mdx's `div.mdx-board`. */
export function boardPropsOf(el: HTMLElement): Partial<BoardProps> {
  const d = el.dataset;
  return { project: d["project"], state: d["state"], assignee: d["assignee"], label: d["label"], q: d["q"], layout: d["layout"], title: d["title"], limit: d["limit"] };
}
