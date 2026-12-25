/* Made by scripts/graph.ts from backend/graphql/jobs.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Job, JobList, JobStartInput, MarketJobLogsInput, MarketJobStartInput, MarketJobStopInput, MarketJobs } from "./jobs-types";

/** The jobs run on the boxes of this box's Swarm, and the boxes that can take one. */
export function jobs<T = JobList>(options: AskOptions = {}): Promise<T> {
  return box.ask("jobs", "query jobs { jobs { boxes { node name ready vcpus memory_mib } jobs { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } } }", {}, options);
}

/** A job's state and the end of what it wrote. */
export function jobLogs<T = Job>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("jobLogs", "query jobLogs($id: String!) { jobLogs(id: $id) { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } }", given, options);
}

/** The jobs this box rents on the mesh, and the images and memory the edge lets a job use. */
export function marketJobs<T = MarketJobs>(options: AskOptions = {}): Promise<T> {
  return box.ask("marketJobs", "query marketJobs { marketJobs { available schizo rules { images memoryMibPerVcpu } jobs { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } } }", {}, options);
}

/** A rented job's state and the end of what it wrote. */
export function marketJobLogs<T = Job>(given: { input: MarketJobLogsInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketJobLogs", "query marketJobLogs($input: MarketJobLogsInput!) { marketJobLogs(input: $input) { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } }", given, options);
}

/** Run a container once on one box of the Swarm. It has no network; what it writes to its output is kept. */
export function jobStart<T = Job>(given: { input: JobStartInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("jobStart", "mutation jobStart($input: JobStartInput!) { jobStart(input: $input) { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } }", given, options);
}

/** Stop a job and keep what it wrote. */
export function jobStop<T = Job>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("jobStop", "mutation jobStop($id: String!) { jobStop(id: $id) { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } }", given, options);
}

/** Run a container once on the mesh, paid in vCPU-hours from this box's compute orders, or free on this box when paid is false. */
export function marketJobStart<T = Job>(given: { input: MarketJobStartInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketJobStart", "mutation marketJobStart($input: MarketJobStartInput!) { marketJobStart(input: $input) { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } }", given, options);
}

/** Stop a rented job; the time it ran is charged. */
export function marketJobStop<T = Job>(given: { input: MarketJobStopInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketJobStop", "mutation marketJobStop($input: MarketJobStopInput!) { marketJobStop(input: $input) { id state outcome createdAt startedAt endedAt exitCode why node owner order vcpuHoursDrawn vcpuHoursCharged logs image vcpu memoryMib maxSeconds command } }", given, options);
}
