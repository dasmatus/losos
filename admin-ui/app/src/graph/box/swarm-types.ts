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
  ingress: boolean;
  services: SwarmNetService[];
}

export interface SwarmNetService {
  name: string;
  address: string | null;
  tasks: string[];
}

export interface SwarmNetBox {
  address: string;
  at: string;
}

export interface SwarmStartInput {
  advertiseAddr?: string | null;
}

export interface SwarmJoinInput {
  advertiseAddr?: string | null;
  manager: string;
  token: string;
}
