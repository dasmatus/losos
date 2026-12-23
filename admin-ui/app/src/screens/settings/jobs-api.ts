/* Settings › Mesh › Jobs talks to two places with one shape: the box's own
 * Swarm (backend/src/http/routes_jobs.rs) and, through the box, the edge
 * the mesh's rented jobs run by (backend/src/http/market_jobs.rs). */

import { swarmCall } from "./swarm-api";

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
  node?: string;
  vcpuHoursCharged?: number | null;
  logs?: string;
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

export interface JobsView {
  /** Null when this box manages no Swarm. */
  boxes: JobBox[] | null;
  own: Job[];
  /** Null when no edge runs jobs. */
  rules: JobRules | null;
  rented: Job[];
}

interface Rented {
  rules?: JobRules;
  jobs?: Job[];
}

/** Both lists. An edge that does not answer leaves the box's own standing. */
export async function getJobs(signal: AbortSignal): Promise<JobsView> {
  const [own, rented] = await Promise.all([
    swarmCall<{ boxes?: JobBox[] | null; jobs?: Job[] }>("/api/jobs", { method: "GET", signal }),
    swarmCall<Rented>("/api/market/jobs", { method: "GET", signal }).catch((): Rented => ({})),
  ]);
  return {
    boxes: own.boxes ?? null,
    own: own.jobs ?? [],
    rules: rented.rules ?? null,
    rented: rented.jobs ?? [],
  };
}

export function startJob(place: JobPlace, ask: JobAsk): Promise<Job> {
  return place.kind === "box"
    ? swarmCall<Job>("/api/jobs", { method: "POST", body: { node: place.node, ...ask } })
    : swarmCall<Job>("/api/market/jobs", { method: "POST", body: { paid: place.paid, ...ask } });
}

export function readJob(job: Job, signal: AbortSignal): Promise<Job> {
  return job.node !== undefined
    ? swarmCall<Job>(`/api/jobs/${job.id}/logs`, { method: "GET", signal })
    : swarmCall<Job>("/api/market/jobs/logs", { method: "POST", body: { job: job.id }, signal });
}

export function stopJob(job: Job): Promise<Job> {
  return job.node !== undefined
    ? swarmCall<Job>(`/api/jobs/${job.id}/stop`, { method: "POST", body: {} })
    : swarmCall<Job>("/api/market/jobs/stop", { method: "POST", body: { job: job.id } });
}
