/* Settings › Mesh's Docker Swarm section reads lososd's GET /api/swarm
 * (backend/src/http/routes_swarm.rs): where this box stands in a Swarm. */

import { swarmStatus } from "@/graph/box/swarm";

export interface SwarmNode {
  id: string;
  hostname: string;
  role: string;
  status: string;
  availability: string;
  addr: string;
}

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

/** GET /api/swarm */
export function getSwarm(signal?: AbortSignal): Promise<SwarmStatus> {
  return swarmStatus<SwarmStatus>({ signal });
}
