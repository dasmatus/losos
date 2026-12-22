/* The shapes the tracker checks stand in for: what
 * backend/src/forge/tracker/api.rs answers, cut to what the pages read. */

export interface State {
  id: number;
  projectId: number;
  name: string;
  category: string;
  color: string;
  position: number;
}

export interface Label {
  id: number;
  name: string;
  color: string;
  description: string;
}

export interface Issue {
  id: number;
  projectId: number;
  key: string;
  number: number;
  title: string;
  body: string;
  state: State;
  priority: number;
  estimate: null;
  assignee: string | null;
  creator: string;
  cycleId: null;
  parentId: null;
  parentKey: null;
  due: null;
  sort: number;
  repo: { owner: string; name: string; number: number };
  labels: Label[];
  comments: number;
  children: number;
  childrenClosed: number;
  created: string;
  updated: string;
  startedAt: null;
  completedAt: null;
  canceledAt: null;
  url: string;
}

export interface Project {
  id: number;
  key: string;
  name: string;
  description: string;
  color: string;
  lead: string;
  visibility: string;
  archived: boolean;
  created: string;
  updated: string;
  repos: { owner: string; name: string; defaultBranch: string }[];
  permission: string;
  states: State[];
  labels: Label[];
  cycles: never[];
  counts: { total: number; open: number; started: number };
  members: never[];
}

/* A call the stand-in API recorded, body as POST/PATCH sent it. */
export interface Call {
  method: string;
  path: string;
  body: any;
}

export interface Pin {
  kind: string;
  key: string;
}

export interface Model {
  project: Project;
  issues: Issue[];
  calls: Call[];
  next: number;
  pins: Pin[] | null;
  puts: Pin[][];
}
