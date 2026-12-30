/* Settings › Mesh › Jobs talks to two places with one shape: the box's own
 * Swarm (backend/src/http/routes_jobs.rs) and, through the box, the edge
 * the mesh's rented jobs run by (backend/src/http/market_jobs.rs). */

import { jobLogs, jobStart, jobStop, jobs, marketJobLogs, marketJobStart, marketJobStop, marketJobs } from "@/graph/box/jobs";

export type JobState = "queued" | "running" | "done" | "failed" | "interrupted";

export interface JobAsk {
  image: string;
  vcpu: number;
  memoryMib: number;
  maxSeconds: number;
  command: string[];
}

export interface Job extends JobAsk {
  id: string;
  state: JobState;
  outcome: string | null;
  createdAt: number;
  startedAt: number | null;
  endedAt: number | null;
  exitCode: number | null;
  why: string | null;
  /** The box it runs on; the edge never says which one a rented job got. */
  node?: string | null;
  vcpuHoursCharged?: number | null;
  logs?: string | null;
}

export interface JobBox {
  node: string;
  name: string;
  ready: boolean;
  vcpus: number;
  memory_mib: number;
}

export interface JobRules {
  images: string[];
  memoryMibPerVcpu: number | null;
}

/** Where a job goes: a box of this Swarm, or the mesh through the edge. */
export type JobPlace = { kind: "box"; node: string } | { kind: "mesh"; paid: boolean };

/** The box's own jobs; `boxes` is null when it manages no Swarm. */
export interface OwnJobs {
  boxes: JobBox[] | null;
  jobs: Job[] | null;
}

/** The jobs rented through the edge; `rules` is null when none runs jobs. */
export interface RentedJobs {
  rules: JobRules | null;
  jobs: Job[] | null;
}

export interface JobsView {
  boxes: JobBox[] | null;
  rules: JobRules | null;
}

export async function getOwnJobs(signal?: AbortSignal): Promise<OwnJobs> {
  const own = await jobs<Partial<OwnJobs>>({ signal });
  return { boxes: own.boxes ?? null, jobs: own.jobs ?? [] };
}

export async function getRentedJobs(signal?: AbortSignal): Promise<RentedJobs> {
  const rented = await marketJobs<Partial<RentedJobs>>({ signal });
  return { rules: rented.rules ?? null, jobs: rented.jobs ?? [] };
}

export function startJob(place: JobPlace, ask: JobAsk): Promise<Job> {
  return place.kind === "box"
    ? jobStart<Job>({ input: { node: place.node, ...ask } })
    : marketJobStart<Job>({ input: { paid: place.paid, ...ask } });
}

export function readJob(job: Job, signal: AbortSignal): Promise<Job> {
  return job.node != null
    ? jobLogs<Job>({ id: job.id }, { signal })
    : marketJobLogs<Job>({ input: { job: job.id } }, { signal });
}

export function stopJob(job: Job): Promise<Job> {
  return job.node != null
    ? jobStop<Job>({ id: job.id })
    : marketJobStop<Job>({ input: { job: job.id } });
}
