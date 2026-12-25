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
  /** standard, glacierInstant, glacier or deepArchive. */
  storageClass: string;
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
  /** Polls in a row that could not read its unit; null when the last one could. */
  unknownPolls: number | null;
}

export interface Erase {
  phase: string;
  backup: boolean;
  startedAt: number;
  /** Set once the countdown starts. */
  deadline: number | null;
  secondsLeft: number | null;
  /** The backup job while it backs up, the rebuild while it resets. */
  job: string | null;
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
  /** The folder in the bucket. Left out, the bucket's top, whatever was set before. */
  prefix?: string | null;
  /** Left out, none, whatever was set before. */
  region?: string | null;
  accessKeyId: string;
  /** Left out, the stored one stays. */
  secretAccessKey?: string | null;
  /** standard, glacierInstant, glacier or deepArchive. standard when left out; the others need AWS. */
  storageClass?: string | null;
}

export interface BackupTargetForget {
  /** Always null: no bucket is set. */
  target: BackupTarget | null;
}

export interface BackupTargetBought {
  target: BackupTarget;
  /** The edge took this box's key for the order. */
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

export interface EraseCancel {
  /** Always null: no erase is under way any more. */
  erase: Erase | null;
}

export interface EraseStartInput {
  backup: boolean;
}

export interface GetRecoveryCode {
  code: string;
  /** This call made it: the box had none. */
  minted: boolean;
}
