/* Made by scripts/graph.ts from backend/graphql/devices.graphql: change that. */

export interface Schizo {
  on: boolean;
  full: boolean;
  /** When it last changed, Unix seconds; 0 for never. */
  since: number;
  devices: SchizoDevice[];
  /** The wipe order given by the duress code, or null. */
  wipe: SchizoWipe | null;
}

export interface SchizoWipe {
  id: string;
  /** Unix seconds. */
  at: number;
}

export interface SchizoDevice {
  id: string;
  name: string;
  /** When it last checked in, Unix seconds. */
  seen: number | null;
  /** When it confirmed the wipe order, Unix seconds. */
  wiped: number | null;
  onion: string | null;
}

export interface SchizoInput {
  on: boolean;
  /** Whether the duress code is armed. Turned off when left out, and the code forgotten. */
  full?: boolean | null;
  /** Needed on every call with full true: the old code is never kept. */
  duress?: string | null;
}

export interface DeviceBackups {
  cloud: DeviceCredential | null;
  repos: DeviceCredential | null;
  /** True when this box runs no LosOS Repos; null otherwise. */
  reposOff: boolean | null;
  /** Why one of the two is missing. */
  problems: string[] | null;
}

export interface DeviceCredential {
  user: string;
  /** For LosOS Cloud. */
  appPassword: string | null;
  /** For LosOS Repos. */
  token: string | null;
  path: string;
}

export interface DeviceBackupsInput {
  device: string;
  /** cloud or repos, for one of them; both when left out. */
  only?: string | null;
}

export interface JoinedComputers {
  computers: JoinedComputer[];
}

export interface JoinedComputer {
  id: string;
  device: string;
  joinedBy: string | null;
  created: number;
  lastUsed: number | null;
}

export interface JoinedComputerToken {
  /** Shown this once; only its hash is kept. */
  token: string;
  computer: JoinedComputer;
}

export interface JoinedComputerInput {
  device: string;
}

export interface Removed {
  removed: boolean;
}

export interface DeviceCredentialInput {
  password: string;
  device: string;
}
