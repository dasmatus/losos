/* Made by scripts/graph.ts from backend/graphql/swarm.graphql: change that. */

export interface SwarmStatus {
  available: boolean;
  state: string;
  cluster: string | null;
  advertiseAddr: string | null;
  managers: string[];
  workerToken: string | null;
  managerToken: string | null;
  nodes: SwarmNode[];
}

export interface SwarmNode {
  id: string;
  hostname: string;
  role: string;
  status: string;
  availability: string;
  addr: string;
}

export interface SwarmNetworks {
  daemons: SwarmNetDaemon[];
}

export interface SwarmNetDaemon {
  account: string;
  networks: SwarmNetwork[];
  address: string | null;
  boxes: SwarmNetBox[];
  /** Boxes this one has no key of yet. */
  waiting: string[];
}

export interface SwarmNetwork {
  name: string;
  /** The LAN addresses of the boxes on it, this one's too. */
  boxes: string[];
}

export interface SwarmNetBox {
  address: string;
  at: string;
}

export interface SwarmStartInput {
  /** This box's LAN address, found by itself when left out. */
  advertiseAddr?: string | null;
}

export interface SwarmJoinInput {
  advertiseAddr?: string | null;
  /** host:port. */
  manager: string;
  token: string;
}
