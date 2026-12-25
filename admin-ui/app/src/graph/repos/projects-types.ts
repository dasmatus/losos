/* Made by scripts/graph.ts from backend/src/forge/graph/schema/projects.graphql: change that. */

import type { Cycle, TrackerLabel, WorkflowState } from "./workflow-types";

export interface Project {
  id: number;
  /** `LOS`. */
  key: string;
  name: string;
  description: string;
  color: string;
  lead: string | null;
  /** `private` or `internal`. */
  visibility: string;
  archived: boolean;
  created: string;
  updated: string;
  repos: ProjectRepo[];
  permission: string;
  states: WorkflowState[];
  labels: TrackerLabel[];
  cycles: Cycle[];
  /** On the front page only. */
  counts: ProjectCounts | null;
  /** When the project is asked for by its key. */
  members: Member[] | null;
}

export interface ProjectRepo {
  owner: string;
  name: string;
  defaultBranch: string;
}

export interface ProjectCounts {
  total: number;
  open: number;
  started: number;
}

export interface Member {
  login: string;
  /** `read`, `write` or `admin`. */
  role: string;
}

export interface ProjectInput {
  /** For `projectCreate`, which makes one from the name when it is left out. `projectEdit` ignores it. */
  key?: string | null;
  name?: string | null;
  description?: string | null;
  color?: string | null;
  visibility?: string | null;
  /** For `projectEdit`. `projectCreate` ignores it: whoever makes a project leads it. */
  lead?: string | null;
  /** For `projectEdit`; `projectCreate` ignores it. */
  archived?: boolean | null;
  /** `owner/name` of a repository to start with, for `projectCreate`; `projectEdit` ignores it. */
  repo?: string | null;
}

export interface MemberInput {
  role: string;
}
