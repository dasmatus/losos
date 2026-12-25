/* Mesh CI's part of the box's GraphQL API (backend/graphql/ci.graphql),
 * which lososd's ci plugin takes to losos-ci (backend/src/ci/api.rs). An
 * artifact is a file and has a route of its own. Only the CI pages use it. */

import {
  ciDispatch,
  ciJobLog,
  ciOverview,
  ciRunCancel,
  ciRunnerLend,
  ciRunRead,
  ciRunRerun,
  ciRuns,
  ciWorkflows,
} from "@/graph/box/ci";
import { ApiError, apiPath, getToken, type RequestOptions } from "@/lib/api";

export type CiState = "queued" | "running" | "success" | "failure" | "cancelled" | "skipped" | "error";
export type CiLend = "always" | "window" | "never";

/** This box's runner and whether the mesh's queue answers. */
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

/** A file a job of the run kept with `actions/upload-artifact`, held on
 *  this box whichever box built it. */
export interface CiArtifact {
  job: number;
  name: string;
  size: number;
}

export interface CiRunDetail extends CiRun {
  jobs: CiJob[];
  artifacts: CiArtifact[];
  canChange: boolean;
}

/** GET /api/ci/runs/{id}/artifacts/{name} — the artifact as a gzipped tar. */
export async function downloadCiArtifact(run: number, name: string): Promise<Blob> {
  const headers: Record<string, string> = {};
  const bearer = getToken();
  if (bearer !== null) headers["Authorization"] = `Bearer ${bearer}`;
  const path = `/api/ci/runs/${run}/artifacts/${encodeURIComponent(name)}`;
  const res = await fetch(apiPath(path), { headers, cache: "no-store", credentials: "same-origin" });
  if (!res.ok) throw new ApiError(res.status, res.statusText);
  return res.blob();
}

export interface CiLog {
  state: CiState;
  from: number;
  next: number;
  text: string;
}

export interface CiWorkflows {
  ref: string;
  sha: string | null;
  canRun: boolean;
  workflows: { file: string; name: string }[];
}

export function getCi(options: RequestOptions = {}): Promise<CiOverview> {
  return ciOverview<CiOverview>(options);
}

/** When this box lends its runner. Administrators. */
export function setCiLend(lend: CiLend): Promise<{ lend: CiLend }> {
  return ciRunnerLend<{ lend: CiLend }>({ input: { lend } });
}

/** Newest first, only repositories this person reads. */
export function getCiRuns(
  filter: { owner?: string; repo?: string; before?: number } = {},
  options: RequestOptions = {},
): Promise<{ runs: (CiRun & { jobs: CiJobSummary[] })[] }> {
  return ciRuns<{ runs: (CiRun & { jobs: CiJobSummary[] })[] }>(filter, options);
}

export function getCiRun(id: number, options: RequestOptions = {}): Promise<CiRunDetail> {
  return ciRunRead<CiRunDetail>({ id }, options);
}

/** The log from byte `from` on. */
export function getCiLog(job: number, from = 0, options: RequestOptions = {}): Promise<CiLog> {
  return ciJobLog<CiLog>({ id: job, from }, options);
}

export function cancelCiRun(id: number): Promise<{ id: number }> {
  return ciRunCancel({ id });
}

/** A new run of the same commit. */
export function rerunCiRun(id: number): Promise<{ id: number }> {
  return ciRunRerun({ id });
}

/** The workflows of a branch that take workflow_dispatch. */
export function getCiWorkflows(
  owner: string,
  repo: string,
  ref = "",
  options: RequestOptions = {},
): Promise<CiWorkflows> {
  return ciWorkflows({ owner, repo, ref }, options);
}

/** Run a workflow by hand. */
export function dispatchCi(owner: string, repo: string, workflow: string, ref = ""): Promise<{ id: number }> {
  return ciDispatch({ input: { owner, repo, workflow, ref } });
}
