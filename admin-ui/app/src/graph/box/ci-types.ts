/* Made by scripts/graph.ts from backend/graphql/ci.graphql: change that. */

export interface CiOverview {
  box: string;
  /** `always`, `window` (inside the compute window) or `never`. */
  lend: string;
  lendingNow: boolean;
  window: CiOverviewWindow | null;
  mesh: boolean;
  privateOnMesh: boolean;
  canChange: boolean;
}

export interface CiOverviewWindow {
  start: string;
  end: string;
}

export interface CiRunnerLend {
  lend: string;
}

export interface CiRunnerLendInput {
  /** `always`, `window` or `never`. */
  lend: string;
}

export interface CiRuns {
  runs: CiRunsRun[];
}

export interface CiRunsRun {
  id: number;
  owner: string;
  repo: string;
  private: boolean;
  workflowFile: string;
  workflowName: string;
  number: number;
  event: string;
  sha: string;
  gitRef: string;
  title: string;
  actor: string;
  state: string;
  message: string;
  created: number;
  started: number | null;
  finished: number | null;
  jobs: CiJobSummary[];
}

export interface CiJobSummary {
  name: string;
  state: string;
  runner: string;
}

export interface CiRunDetail {
  jobs: CiJob[];
  artifacts: CiArtifact[];
  canChange: boolean;
  id: number;
  owner: string;
  repo: string;
  private: boolean;
  workflowFile: string;
  workflowName: string;
  number: number;
  event: string;
  sha: string;
  gitRef: string;
  title: string;
  actor: string;
  state: string;
  message: string;
  created: number;
  started: number | null;
  finished: number | null;
}

export interface CiJob {
  id: number;
  runId: number;
  jobKey: string;
  name: string;
  matrix: unknown;
  state: string;
  /** `box`: this box's runner. `mesh`: any box of the mesh. `desktop:<computer>`: that LosOS Desktop computer. Empty for a job that was never placed. */
  placement: string;
  runner: string;
  exitCode: number | null;
  outputs: unknown;
  continueOnError: boolean;
  logLen: number;
  created: number;
  started: number | null;
  finished: number | null;
}

export interface CiArtifact {
  job: number;
  name: string;
  size: number;
}

export interface CiRunCancel {
  id: number;
}

export interface CiRunRerun {
  id: number;
}

export interface CiLog {
  state: string;
  from: number;
  next: number;
  text: string;
}

export interface CiWorkflows {
  /** The full name of the branch or tag. */
  ref: string;
  /** Its commit, when it has one. */
  sha: string | null;
  canRun: boolean;
  workflows: CiWorkflowsWorkflow[];
}

export interface CiWorkflowsWorkflow {
  file: string;
  name: string;
}

export interface CiDispatch {
  id: number;
}

export interface CiDispatchInput {
  owner: string;
  repo: string;
  /** The path of the workflow's file. */
  workflow: string;
  /** The branch or tag, the default branch when left out. */
  ref?: string | null;
}
