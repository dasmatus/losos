/* The install progress API's JSON shapes and the enums the browser reads
 * them through (backend/src/install_watch/state.rs). */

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

export interface WatchStep {
  id: string;
  todo: string;
  doing: string;
  status: StepStatus;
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
  progressPercent: number;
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
  kind: "status" | "log";
  data: WatchSnapshot | LogEntry;
}
