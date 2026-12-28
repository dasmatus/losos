/* Made by scripts/graph.ts from backend/graphql/jobs.graphql: change that. */

export interface JobList {
  /** The boxes that can take one; null when this box is in no Swarm. */
  boxes: JobBox[] | null;
  jobs: Job[];
}

export interface JobBox {
  node: string;
  name: string;
  ready: boolean;
  vcpus: number;
  memory_mib: number;
}

export interface Job {
  id: string;
  state: string;
  outcome: string | null;
  createdAt: number;
  startedAt: number | null;
  endedAt: number | null;
  exitCode: number | null;
  why: string | null;
  /** The box it runs on; the edge never says which one a rented job got. */
  node: string | null;
  /** Who started it, on this box's own Swarm. */
  owner: string | null;
  /** The compute order that pays for a rented one; null for a free one. */
  order: string | null;
  vcpuHoursDrawn: number | null;
  /** What a rented one cost, once it has ended. */
  vcpuHoursCharged: number | null;
  /** Only in the answer of the two log fields. */
  logs: string | null;
  image: string;
  vcpu: number;
  memoryMib: number;
  maxSeconds: number;
  command: string[];
}

export interface JobStartInput {
  image: string;
  vcpu: number;
  memoryMib: number;
  maxSeconds: number;
  /** The image's own when left out. */
  command?: string[] | null;
  node: string;
}

export interface MarketJobs {
  /** False while schizo mode is on. A market that is out of reach is an error instead. */
  available: boolean;
  /** Schizo mode is on, so the market is off for this box. Absent otherwise. */
  schizo: boolean | null;
  rules: JobRules | null;
  jobs: Job[] | null;
}

export interface JobRules {
  images: string[];
  memoryMibPerVcpu: number | null;
}

export interface MarketJobStartInput {
  image: string;
  vcpu: number;
  memoryMib: number;
  maxSeconds: number;
  /** The image's own when left out. */
  command?: string[] | null;
  /** Free on this box when left out. */
  paid?: boolean | null;
}

export interface MarketJobLogsInput {
  job: string;
}

export interface MarketJobStopInput {
  job: string;
}
