/* Made by scripts/graph.ts from backend/graphql/backup.graphql: change that. */

export interface Backup {
  target: BackupTarget | null;
  last: BackupReport | null;
  job: BackupJob | null;
  erase: Erase | null;
  /** The report the last erase left behind, kept past the wipe. */
  lastErase: EraseOutside | null;
  graceSeconds: number;
}

export interface BackupTarget {
  endpoint: string;
  bucket: string;
  prefix: string;
  region: string;
  accessKeyId: string;
  hasSecret: boolean;
  /** Missing from a box older than the choice: read it as `standard`. */
  storageClass: string | null;
  /** Set when the backups go to storage this box bought on the mesh. The S3 fields are empty then. */
  bought: BoughtStorage | null;
}

export interface BoughtStorage {
  order: string;
  edge: string;
}

export interface BackupReport {
  /** Unix seconds. */
  time: number;
  snapshot: string;
  files: number;
  bytes: number;
}

export interface BackupJob {
  kind: string;
  job: string;
  state: string;
  startedAt: number;
  finishedAt: number | null;
  /** Why it failed, in lososd's words. */
  message: string;
}

export interface Erase {
  phase: string;
  backup: boolean;
  startedAt: number;
  /** Set once the countdown starts. */
  deadline: number | null;
  secondsLeft: number | null;
  cancellable: boolean;
  message: string;
  outside: EraseOutside;
}

export interface EraseOutside {
  hadEdge: boolean;
  domainsRemoved: number;
  listingsClosed: number;
  leftEdge: boolean;
  problems: string[];
  /** Unix seconds; 0 until the erase reached the wipe. */
  erasedAt: number;
}

export interface PostBackupTarget {
  target: BackupTarget;
}

export interface BackupTargetInput {
  endpoint: string;
  bucket: string;
  prefix: string;
  region: string;
  accessKeyId: string;
  secretAccessKey?: string | null;
  storageClass?: string | null;
}

export interface BackupTargetForget {
  target: unknown;
}

export interface BackupTargetBought {
  target: BackupTarget;
  keyed: boolean;
}

export interface BackupTargetBoughtInput {
  order: string;
}

export interface BackupRun {
  job: string;
}

export interface PostBackupRestore {
  job: string;
}

export interface PostBackupRestoreInput {
  code: string;
}

export interface EraseStart {
  erase: Erase;
}

export interface EraseStartInput {
  backup: boolean;
}

export interface GetRecoveryCode {
  code: string;
}
