/* The issue tracker's half of LosOS Repos's GraphQL API
 * (backend/src/forge/graph/schema/). An issue is named by its key
 * (`LOS-12`) and a project by its key (`LOS`) everywhere. */

import * as projects from "@/graph/repos/projects";
import * as home from "@/graph/repos/tracker";
import * as issues from "@/graph/repos/tracker-issues";
import * as talk from "@/graph/repos/tracker-talk";
import * as workflow from "@/graph/repos/workflow";

export type Category = "backlog" | "unstarted" | "started" | "done" | "canceled";

/** 0 none, 1 urgent, 2 high, 3 medium, 4 low. */
export type Priority = 0 | 1 | 2 | 3 | 4;

export type Role = "read" | "write" | "admin";
export type Permission = "none" | Role;

export interface WorkflowState {
  id: number;
  projectId: number;
  name: string;
  category: Category;
  color: string;
  position: number;
}

export interface Label {
  id: number;
  name: string;
  color: string;
  description: string;
}

export interface Cycle {
  id: number;
  projectId: number;
  number: number;
  name: string;
  starts: string;
  ends: string;
}

export interface Project {
  id: number;
  key: string;
  name: string;
  description: string;
  color: string;
  lead: string | null;
  visibility: "private" | "internal";
  archived: boolean;
  created: string;
  updated: string;
  repos: { owner: string; name: string; defaultBranch: string }[];
  permission: Permission;
  states: WorkflowState[];
  labels: Label[];
  cycles: Cycle[];
  counts?: { total: number; open: number; started: number } | null;
  members?: { login: string; role: Role }[] | null;
}

export interface Issue {
  id: number;
  projectId: number;
  key: string;
  number: number;
  title: string;
  body: string;
  state: WorkflowState;
  priority: Priority;
  estimate: number | null;
  assignee: string | null;
  creator: string;
  cycleId: number | null;
  parentId: number | null;
  parentKey: string | null;
  due: string | null;
  sort: number;
  repo: { owner: string; name: string; number: number } | null;
  labels: Label[];
  comments: number;
  children: number;
  childrenClosed: number;
  created: string;
  updated: string;
  startedAt: string | null;
  completedAt: string | null;
  canceledAt: string | null;
  url: string;
}

export interface Comment {
  id: number;
  author: string;
  body: string;
  created: string;
  updated: string;
}

export interface Activity {
  id: number;
  actor: string;
  kind: string;
  detail: Record<string, unknown>;
  created: string;
}

export type RelationKind = "blocks" | "blocked_by" | "relates" | "duplicates" | "duplicated_by";

export interface Summary {
  key: string;
  title: string;
  state: WorkflowState;
  priority: Priority;
  assignee: string | null;
  url: string;
}

export interface Relation {
  id: number;
  kind: RelationKind;
  issue: Summary;
}

export interface Link {
  id: number;
  kind: "commit" | "pull";
  owner: string;
  repo: string;
  target: string;
  title: string;
  actor: string;
  closes: boolean;
  created: string;
  url: string;
}

/** One issue with everything around it. Where a list row has counts of
 *  comments and sub-issues, this has the lists. */
export interface IssueDetail extends Omit<Issue, "comments" | "children"> {
  project: Project;
  comments: Comment[];
  children: Issue[];
  activity: Activity[];
  relations: Relation[];
  links: Link[];
  parent?: Summary | null;
  subscribers: string[];
  subscribed: boolean;
  permission: Permission;
}

/** What a list shows; every field narrows it (backend/forge-core/src/tracker/filter). */
export interface Filter {
  project?: string[];
  category?: string[];
  state?: number[];
  assignee?: string[];
  creator?: string[];
  priority?: number[];
  label?: string[];
  cycle?: string[];
  parent?: string;
  due?: string;
  q?: string;
  sort?: "manual" | "priority" | "updated" | "created" | "due";
}

export type Layout = "list" | "board";
export type GroupBy = "state" | "assignee" | "priority" | "project" | "cycle" | "none";

export interface View {
  id: number;
  owner: string;
  name: string;
  query: Filter;
  layout: Layout;
  groupBy: GroupBy;
  shared: boolean;
  created: string;
}

export interface InboxItem {
  id: number;
  ticketId: number;
  kind: "assigned" | "mention" | "comment" | "state" | "link";
  actor: string;
  detail: Record<string, unknown>;
  created: string;
  read: boolean;
  issue: Issue;
}

export interface Home {
  me: string | null;
  projects: Project[];
  views: View[];
  unread: number;
  assigned: number;
  people: { login: string; fullName: string }[];
  ai: boolean;
  today: string;
}

/** A new issue or a change: a field left out stays, `null` clears it. */
export interface Fields {
  project?: string;
  title?: string;
  body?: string;
  state?: number;
  category?: Category;
  priority?: number;
  estimate?: number | null;
  assignee?: string | null;
  cycle?: number | null;
  parent?: string | null;
  due?: string | null;
  sort?: number;
  labels?: string[];
  addLabels?: string[];
  removeLabels?: string[];
  repo?: string;
}

/** The filter as the API's arguments: a list is text with commas between,
 *  anything else keeps its type. */
function given(filter: Filter & { limit?: number }): Parameters<typeof issues.trackerIssues>[0] {
  const sent = Object.entries(filter).map(([name, value]) => [name, Array.isArray(value) ? value.join(",") : value] as const);
  return Object.fromEntries(sent.filter(([, value]) => value != null && value !== ""));
}

export const tracker = {
  home: (signal?: AbortSignal) => home.trackerHome<Home>({ signal }),
  issues: (filter: Filter, signal?: AbortSignal) =>
    issues.trackerIssues<{ issues: Issue[] }>(given(filter), { signal }).then((found) => found.issues),
  issue: (key: string, signal?: AbortSignal) => issues.trackerIssue<IssueDetail>({ key }, { signal }),
  create: (input: Fields) => issues.issueCreate<IssueDetail>({ input }),
  edit: (key: string, input: Fields) => issues.issueEdit<IssueDetail>({ key, input }),
  bulk: (keys: string[], change: Fields) => issues.issuesEdit({ input: { keys, change } }),
  remove: (key: string) => issues.issueDelete({ key }),
  comment: (key: string, body: string) => talk.issueCommentCreate<Comment>({ key, input: { body } }),
  editComment: (id: number, body: string) => talk.issueCommentEdit({ id, input: { body } }),
  removeComment: (id: number) => talk.issueCommentDelete({ id }),
  relate: (key: string, kind: RelationKind, other: string) => talk.issueRelate({ key, input: { kind, other } }),
  unrelate: (id: number) => talk.issueUnrelate({ id }),
  follow: (key: string, on: boolean) => (on ? talk.issueFollow({ key }) : talk.issueUnfollow({ key })),
  ai: (key: string, task: "breakdown" | "summary") => issues.issueAi({ key, input: { task } }),
  project: (key: string, signal?: AbortSignal) => projects.project<Project>({ key }, { signal }),
  repoProject: (owner: string, repo: string, signal?: AbortSignal) =>
    projects.repoProject<Project>({ owner, repo }, { signal }),
  createProject: (input: { name: string; key?: string; description?: string; visibility?: string; repo?: string }) =>
    projects.projectCreate<Project>({ input }),
  editProject: (key: string, input: { name?: string; description?: string; visibility?: string; archived?: boolean }) =>
    projects.projectEdit<Project>({ key, input }),
  addCycle: (key: string, input: { name: string; starts: string; ends: string }) =>
    workflow.cycleCreate<Cycle>({ key, input }),
  saveView: (input: { name: string; query: Filter; layout: Layout; groupBy: GroupBy; shared?: boolean }) =>
    home.viewCreate<View>({ input }),
  removeView: (id: number) => home.viewDelete({ id }),
  inbox: (signal?: AbortSignal) => home.trackerInbox<{ items: InboxItem[]; unread: number }>({ signal }),
  markRead: (ids?: number[], read = true) => home.inboxRead({ input: ids === undefined ? { read } : { ids, read } }),
  /** A calendar file of one issue's due date, or of everything given to me. */
  calendarUrl: (key?: string) =>
    key === undefined ? "/repos/api/v1/tracker/calendar.ics" : `/repos/api/v1/tracker/issues/${encodeURIComponent(key)}/calendar.ics`,
};

export const CATEGORY_ORDER: Category[] = ["backlog", "unstarted", "started", "done", "canceled"];

export function closed(c: Category): boolean {
  return c === "done" || c === "canceled";
}

/** Urgent first, none last, as the server sorts. */
export function priorityRank(p: number): number {
  return p === 0 ? 5 : p;
}
