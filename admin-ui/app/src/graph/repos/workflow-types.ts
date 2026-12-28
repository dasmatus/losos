/* Made by scripts/graph.ts from backend/src/forge/graph/schema/workflow.graphql: change that. */

export interface Made {
  id: number;
}

export interface WorkflowState {
  id: number;
  projectId: number;
  name: string;
  /** `backlog`, `unstarted`, `started`, `done` or `canceled`. */
  category: string;
  color: string;
  position: number;
}

export interface TrackerLabel {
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

export interface NewStateInput {
  name: string;
  /** `backlog`, `unstarted`, `started`, `done` or `canceled`. */
  category: string;
  color?: string | null;
}

export interface StateEditInput {
  name?: string | null;
  color?: string | null;
  position?: number | null;
}

export interface LabelInput {
  name?: string | null;
  color?: string | null;
  description?: string | null;
}

export interface CycleInput {
  name?: string | null;
  starts?: string | null;
  ends?: string | null;
}
