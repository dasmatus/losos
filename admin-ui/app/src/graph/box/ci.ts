/* Made by scripts/graph.ts from backend/graphql/ci.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { CiDispatch, CiDispatchInput, CiLog, CiOverview, CiRunCancel, CiRunDetail, CiRunRerun, CiRunnerLend, CiRunnerLendInput, CiRuns, CiWorkflows } from "./ci-types";

/** Mesh CI on this box: when it lends its runner, and whether the mesh's queue answers. */
export function ciOverview<T = CiOverview>(options: AskOptions = {}): Promise<T> {
  return box.ask("ciOverview", "query ciOverview { ciOverview { box lend lendingNow window { start end } mesh privateOnMesh canChange } }", {}, options);
}

/** Mesh CI runs, newest first. */
export function ciRuns<T = CiRuns>(given: { owner?: string | null; repo?: string | null; before?: number | null; limit?: number | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("ciRuns", "query ciRuns($owner: String, $repo: String, $before: Int, $limit: Int) { ciRuns(owner: $owner, repo: $repo, before: $before, limit: $limit) { runs { id owner repo private workflowFile workflowName number event sha gitRef title actor state message created started finished jobs { name state runner } } } }", given, options);
}

/** One Mesh CI run with its jobs. */
export function ciRunRead<T = CiRunDetail>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return box.ask("ciRunRead", "query ciRunRead($id: Int!) { ciRunRead(id: $id) { jobs { id runId jobKey name matrix state placement runner exitCode outputs continueOnError logLen created started finished } artifacts { job name size } canChange id owner repo private workflowFile workflowName number event sha gitRef title actor state message created started finished } }", given, options);
}

/** One Mesh CI job's log. */
export function ciJobLog<T = CiLog>(given: { id: number; from?: number | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("ciJobLog", "query ciJobLog($id: Int!, $from: Int) { ciJobLog(id: $id, from: $from) { state from next text } }", given, options);
}

/** The workflows Mesh CI can run. */
export function ciWorkflows<T = CiWorkflows>(given: { owner: string; repo: string; ref?: string | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("ciWorkflows", "query ciWorkflows($owner: String!, $repo: String!, $ref: String) { ciWorkflows(owner: $owner, repo: $repo, ref: $ref) { ref sha canRun workflows { file name } } }", given, options);
}

/** Whether this box lends itself to the mesh's Mesh CI jobs. */
export function ciRunnerLend<T = CiRunnerLend>(given: { input: CiRunnerLendInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("ciRunnerLend", "mutation ciRunnerLend($input: CiRunnerLendInput!) { ciRunnerLend(input: $input) { lend } }", given, options);
}

/** Cancel a Mesh CI run. */
export function ciRunCancel<T = CiRunCancel>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return box.ask("ciRunCancel", "mutation ciRunCancel($id: Int!) { ciRunCancel(id: $id) { id } }", given, options);
}

/** Run a Mesh CI run again. */
export function ciRunRerun<T = CiRunRerun>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return box.ask("ciRunRerun", "mutation ciRunRerun($id: Int!) { ciRunRerun(id: $id) { id } }", given, options);
}

/** Run a workflow of a LosOS Repos repository by hand. */
export function ciDispatch<T = CiDispatch>(given: { input: CiDispatchInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("ciDispatch", "mutation ciDispatch($input: CiDispatchInput!) { ciDispatch(input: $input) { id } }", given, options);
}
