/* Made by scripts/graph.ts from backend/src/forge/graph/schema/tracker-issues.graphql: change that. */

import type { Project } from "./projects-types";
import type { IssueActivity, IssueLink, IssueRelation, IssueSummary, TrackerComment } from "./tracker-talk-types";
import type { TrackerLabel, WorkflowState } from "./workflow-types";

export interface TrackerIssues {
  issues: TrackerIssue[];
}

export interface TrackerIssue {
  id: number;
  projectId: number;
  /** `LOS-12`. */
  key: string;
  number: number;
  title: string;
  body: string;
  state: WorkflowState;
  /** 0 none, 1 urgent, 2 high, 3 medium, 4 low. */
  priority: number;
  estimate: number | null;
  assignee: string | null;
  creator: string;
  cycleId: number | null;
  parentId: number | null;
  parentKey: string | null;
  due: string | null;
  sort: number;
  repo: RepoNumber | null;
  labels: TrackerLabel[];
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

export interface RepoNumber {
  owner: string;
  name: string;
  number: number;
}

export interface TrackerIssueDetail {
  id: number;
  projectId: number;
  key: string;
  number: number;
  title: string;
  body: string;
  state: WorkflowState;
  priority: number;
  estimate: number | null;
  assignee: string | null;
  creator: string;
  cycleId: number | null;
  parentId: number | null;
  parentKey: string | null;
  due: string | null;
  sort: number;
  repo: RepoNumber | null;
  labels: TrackerLabel[];
  comments: TrackerComment[];
  children: TrackerIssue[];
  childrenClosed: number;
  created: string;
  updated: string;
  startedAt: string | null;
  completedAt: string | null;
  canceledAt: string | null;
  url: string;
  project: Project;
  parent: IssueSummary | null;
  activity: IssueActivity[];
  relations: IssueRelation[];
  links: IssueLink[];
  subscribers: string[];
  /** Whether the caller follows it. */
  subscribed: boolean;
  permission: string;
}

export interface IssuesChanged {
  changed: string[];
}

export interface IssueAi {
  text: string;
  items: string[];
}

export interface IssueInput {
  /** A project's key. */
  project?: string | null;
  title?: string | null;
  body?: string | null;
  /** A state's id, or a `category` for the project's first state of it. */
  state?: number | null;
  category?: string | null;
  priority?: number | null;
  estimate?: number | null;
  assignee?: string | null;
  cycle?: number | null;
  /** The parent's key. */
  parent?: string | null;
  due?: string | null;
  sort?: number | null;
  /** The whole set of labels; `addLabels` and `removeLabels` change it. */
  labels?: string[] | null;
  addLabels?: string[] | null;
  removeLabels?: string[] | null;
  /** `owner/name` of a repository of the project. */
  repo?: string | null;
}

export interface IssuesInput {
  keys: string[];
  change: IssueInput;
}

export interface IssueAiInput {
  task: string;
}
