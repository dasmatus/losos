/* Made by scripts/graph.ts from backend/graphql/t3code-env.graphql: change that. */

export interface T3CodeExecResult {
  /** The T3 Code box that ran the command. */
  box: string;
  /** Null when the command was killed by a signal or timed out. */
  exitCode: number | null;
  /** The signal that killed the command, if one did. */
  signal: number | null;
  stdout: string;
  stderr: string;
  /** The command ran out of time and was killed. */
  timedOut: boolean;
  /** Its output was too long and was cut. */
  truncated: boolean;
}

export interface T3CodeFileReadResult {
  /** The T3 Code box that read the file. */
  box: string;
  content: string;
  /** The file's size in bytes. */
  size: number;
  /** The byte the content starts at. */
  offset: number;
  /** The read stopped at the limit, not at the end of the file. */
  truncated: boolean;
}

export interface T3CodeFileWriteResult {
  /** The T3 Code box that wrote the file. */
  box: string;
  /** The bytes written. */
  bytes: number;
}

export interface T3CodeFilesResult {
  /** The T3 Code box that listed the directory. */
  box: string;
  entries: T3CodeDirEntry[];
  /** The directory has more entries than the listing kept. */
  truncated: boolean;
}

export interface T3CodeDirEntry {
  name: string;
  /** `file`, `dir`, `symlink` or `other`. */
  kind: string;
  /** Its size in bytes. */
  size: number;
}

export interface T3CodeExecInput {
  command: string;
  args?: string[] | null;
  /** The directory the command runs in. */
  cwd?: string | null;
  /** Seconds it may run, 30 when left out, at most 120. */
  timeoutSecs?: number | null;
  /** Pin the call to one T3 Code box. */
  box?: string | null;
  /** The box key for a balanced call. */
  key?: string | null;
}

export interface T3CodeFileReadInput {
  path: string;
  /** The byte to read from, 0 when left out. */
  offset?: number | null;
  /** The most bytes to read. */
  limit?: number | null;
  /** Pin the call to one T3 Code box. */
  box?: string | null;
  /** The box key for a balanced call. */
  key?: string | null;
}

export interface T3CodeFileWriteInput {
  path: string;
  content: string;
  /** Make the directories leading to the file first. */
  createDirs?: boolean | null;
  /** Pin the call to one T3 Code box. */
  box?: string | null;
  /** The box key for a balanced call. */
  key?: string | null;
}

export interface T3CodeFilesInput {
  path: string;
  /** Pin the call to one T3 Code box. */
  box?: string | null;
  /** The box key for a balanced call. */
  key?: string | null;
}
