/* Made by scripts/graph.ts from backend/src/forge/graph/schema/tracker.graphql: change that. */

import type { Project } from "./projects-types";
import type { TrackerIssue } from "./tracker-issues-types";

export interface TrackerHome {
  /** The caller's login; none for a visitor. */
  me: string | null;
  projects: Project[];
  views: TrackerView[];
  unread: number;
  assigned: number;
  people: TrackerPerson[];
  /** Whether the box's code model helps with issues. */
  ai: boolean;
  /** The box's date. */
  today: string;
}

export interface TrackerPerson {
  login: string;
  fullName: string;
}

export interface TrackerView {
  id: number;
  owner: string;
  name: string;
  query: ViewQuery;
  /** `list` or `board`. */
  layout: string;
  groupBy: string;
  shared: boolean;
  created: string;
}

export interface ViewQuery {
  project: string[] | null;
  category: string[] | null;
  state: number[] | null;
  assignee: string[] | null;
  creator: string[] | null;
  priority: number[] | null;
  label: string[] | null;
  cycle: string[] | null;
  parent: string | null;
  due: string | null;
  q: string | null;
  sort: string | null;
  key: string[] | null;
  limit: number | null;
}

export interface TrackerInbox {
  items: InboxItem[];
  unread: number;
}

export interface InboxItem {
  id: number;
  ticketId: number;
  /** `assigned`, `mention`, `comment`, `state` or `link`. */
  kind: string;
  actor: string;
  detail: unknown;
  created: string;
  read: boolean;
  issue: TrackerIssue;
}

export interface Unread {
  unread: number;
}

export interface ViewInput {
  name?: string | null;
  query?: ViewQueryInput | null;
  layout?: string | null;
  groupBy?: string | null;
  shared?: boolean | null;
}

export interface ViewQueryInput {
  project?: string[] | null;
  category?: string[] | null;
  state?: number[] | null;
  assignee?: string[] | null;
  creator?: string[] | null;
  priority?: number[] | null;
  label?: string[] | null;
  cycle?: string[] | null;
  parent?: string | null;
  due?: string | null;
  q?: string | null;
  sort?: string | null;
  key?: string[] | null;
  limit?: number | null;
}

export interface InboxReadInput {
  /** The items; all of them when left out. */
  ids?: number[] | null;
  /** Read when left out. */
  read?: boolean | null;
}
