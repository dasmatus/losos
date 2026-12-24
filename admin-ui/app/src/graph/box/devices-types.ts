/* Made by scripts/graph.ts from backend/graphql/devices.graphql: change that. */

export interface Schizo {
  on: boolean;
  full: boolean;
  since: number | null;
  devices: SchizoDevice[];
}

export interface SchizoDevice {
  id: string;
  name: string;
  seen: number | null;
  wiped: number | null;
  onion: string | null;
}

export interface SchizoInput {
  on: boolean;
  full?: boolean | null;
  duress?: string | null;
}

export interface DeviceBackups {
  cloud: DeviceCredential | null;
  repos: DeviceCredential | null;
  reposOff: boolean | null;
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
  /** cloud or repos, for just one. */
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
