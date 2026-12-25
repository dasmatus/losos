/* The install progress API's JSON shapes and the enums the browser reads
 * them through (backend/installer-core/src/watch/snapshot.rs). */

export enum InstallStatus {
  Running = "running",
  Succeeded = "succeeded",
  Failed = "failed",
}

export enum StepStatus {
  Pending = "pending",
  Active = "active",
  Done = "done",
}

export enum ConnectionState {
  Connecting = "connecting",
  Live = "live",
  Reconnecting = "reconnecting",
  Rebooting = "rebooting",
}

export enum MeasureUnit {
  Bytes = "bytes",
  Objects = "objects",
}

/** How far the running step has come, in what its command counts. */
export interface Measure {
  unit: MeasureUnit;
  done: number;
  total: number;
}

export interface WatchStep {
  id: string;
  todo: string;
  doing: string;
  status: StepStatus;
  /** Seconds it took, or has taken so far; null before it starts. */
  elapsedSecs: number | null;
}

export interface LogEntry {
  seq: number;
  elapsedSecs: number;
  line: string;
}

export interface WatchSnapshot {
  status: InstallStatus;
  steps: WatchStep[];
  currentStep: number;
  measure: Measure | null;
  drives: string[];
  tpm: boolean;
  hostName: string;
  activity: string | null;
  networkWaitSecs: number | null;
  elapsedSecs: number;
  error: string | null;
  rebooting: boolean;
  addresses: string[];
  logs: LogEntry[];
}

export interface WatchEvent {
  kind: "status" | "log" | "measure";
  data: WatchSnapshot | LogEntry | Measure;
}
