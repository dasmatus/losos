/* Made by scripts/graph.ts from backend/graphql/jobs.graphql: change that. */

export interface JobList {
  boxes: JobBox[] | null;
  jobs: Job[] | null;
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
  vcpuHoursCharged: number | null;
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
  command: string[];
  node: string;
}

export interface MarketJobs {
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
  command: string[];
  paid: boolean;
}

export interface MarketJobLogsInput {
  job: string;
}

export interface MarketJobStopInput {
  job: string;
}
