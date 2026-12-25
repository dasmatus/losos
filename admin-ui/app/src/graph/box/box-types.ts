/* Made by scripts/graph.ts from backend/graphql/box.graphql: change that. */

export interface State {
  mode: string;
  /** True iff mode === 'mesh'. Mirrors losos.sharingMyStorage. */
  sharing: boolean;
}

export interface Settings {
  sharingMyStorage: boolean;
  /** Share with the local edge gateways of this box's own network only. */
  sharingLocally: boolean;
  hostName: string;
  gpuEnable: boolean;
  proxyEnable: boolean;
  clusterEnable: boolean;
  shareCompute: boolean;
  /** HH:MM, 24-hour, in the box's own time zone. */
  computeWindowStart: string;
  /** HH:MM. An end before the start wraps midnight. */
  computeWindowEnd: string;
  /** losos.hardening.malloc: hardened_malloc, for host daemons only. */
  hardeningMalloc: boolean;
  /** losos.hardening.nosmt: halves the core count. */
  hardeningNosmt: boolean;
  /** losos.hardening.usbguard: blocks USB devices absent at boot. */
  hardeningUsbguard: boolean;
}

export interface Status {
  state: string;
  /** 0 while building (coarse), 100 on success. */
  progress: number;
  /** Human-readable; on failure the last rebuild log line. */
  message: string;
  /** Which rebuild this describes. Absent when state is 'idle'. */
  job: string | null;
}

export interface Storage {
  /** Each is null when the box could not read it. */
  totalBytes: number | null;
  usedBytes: number | null;
  /** 0 once the reserve has been claimed. */
  reserveBytes: number | null;
}

export interface Grow {
  /** Measured, not inferred from exit status. The only field worth trusting. */
  grew: boolean;
  beforeBytes: number;
  afterBytes: number;
  claimedBytes: number;
}

export interface StorageDisks {
  disks: DiskRow[];
}

export interface DiskRow {
  path: string;
  name: string;
  sizeBytes: number;
  model: string | null;
  serial: string | null;
  /** Blank, fixed and safe to add. Anything else carries a sentence in `reason`. */
  blank: boolean;
  reason: string | null;
  /** The same as `reason`, for a program; null for a blank disk. */
  refusal: DiskRefusal | null;
}

export interface DiskRefusal {
  /** notADisk, readOnly, removable, usb, tooSmall, systemDisk, partitions, partitionTable, signature, mounted or otherTransport. */
  code: string;
  /** For partitionTable: which kind. */
  table: string | null;
  /** For signature: what was found. */
  found: string | null;
  /** For mounted: where. */
  at: string | null;
}

export interface StorageDiskAdd {
  added: string;
  grow: Grow;
}

export interface StorageDiskAddInput {
  path: string;
  /** The disk's name, typed back. */
  confirm: string;
}

export interface Change {
  job: string;
  /** The commit in the configuration repository, or null when nothing was committed. */
  commit: string | null;
}

export interface ModeChangeInput {
  /** local or mesh. */
  mode: string;
}

export interface FactoryReset {
  job: string;
  /** Always true; tells a reset ack apart from a change ack. */
  reset: boolean;
  /** The commit in the configuration repository, or null when nothing was committed. */
  commit: string | null;
}
