/* Settings › Mesh's Docker Swarm section talks to lososd's Swarm routes
 * (backend/src/http/routes_swarm.rs): where this box's Docker daemon stands
 * in a Swarm, and starting, joining or leaving one. */

import { swarmJoin, swarmLeave, swarmStart, swarmStatus } from "@/graph/box/swarm";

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

function addrBody(advertiseAddr?: string): { advertiseAddr?: string } {
  return advertiseAddr === undefined ? {} : { advertiseAddr };
}

/** GET /api/swarm */
export function getSwarm(signal?: AbortSignal): Promise<SwarmStatus> {
  return swarmStatus<SwarmStatus>({ signal });
}

/** POST /api/swarm/init */
export function initSwarm(advertiseAddr?: string): Promise<SwarmStatus> {
  return swarmStart<SwarmStatus>({ input: addrBody(advertiseAddr) });
}

/** POST /api/swarm/join */
export function joinSwarm(manager: string, token: string, advertiseAddr?: string): Promise<SwarmStatus> {
  return swarmJoin<SwarmStatus>({ input: { manager, token, ...addrBody(advertiseAddr) } });
}

/** POST /api/swarm/leave */
export function leaveSwarm(): Promise<SwarmStatus> {
  return swarmLeave<SwarmStatus>();
}
