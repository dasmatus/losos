/* Mesh CI's answers (backend/src/ci/, through lososd's ci plugin), as
 * lib/api.ts's calls return them. lib/api.ts exports them all again. */

export type CiState = "queued" | "running" | "success" | "failure" | "cancelled" | "skipped" | "error";
export type CiLend = "always" | "window" | "never";

/** GET /api/ci — this box's runner and whether the mesh's queue answers. */
export interface CiOverview {
  box: string;
  lend: CiLend;
  lendingNow: boolean;
  window: { start: string; end: string } | null;
  mesh: boolean;
  privateOnMesh: boolean;
  canChange: boolean;
}

export interface CiJobSummary {
  name: string;
  state: CiState;
  runner: string;
}

export interface CiRun {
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
  state: CiState;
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
  matrix: Record<string, unknown>;
  state: CiState;
  /** `box`: this box's runner. `mesh`: any box of the mesh. */
  placement: "box" | "mesh";
  runner: string;
  exitCode: number | null;
  outputs: Record<string, unknown>;
  continueOnError: boolean;
  logLen: number;
  created: number;
  started: number | null;
  finished: number | null;
}

export interface CiRunDetail extends CiRun {
  jobs: CiJob[];
  canChange: boolean;
}

export interface CiLog {
  state: CiState;
  from: number;
  next: number;
  text: string;
}

export interface CiWorkflows {
  ref: string | null;
  sha: string | null;
  canRun: boolean;
  workflows: { file: string; name: string }[];
}
