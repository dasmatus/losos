/* Settings › Mesh's Docker Swarm section talks to lososd's Swarm routes
 * (backend/src/http/routes_swarm.rs): where this box's Docker daemon stands
 * in a Swarm, and starting, joining or leaving one. @/lib/api keeps its
 * transport private, so this file carries the calls with the same token
 * and 401 handling. */

import { ApiError, apiPath, dropToken, getToken } from "@/lib/api";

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

export async function swarmCall<T>(path: string, init: { method: "GET" | "POST"; body?: unknown; signal?: AbortSignal }): Promise<T> {
  const headers: Record<string, string> = {};
  const token = getToken();
  if (token !== null) headers["Authorization"] = `Bearer ${token}`;
  if (init.body !== undefined) headers["Content-Type"] = "application/json";
  const request: RequestInit = { method: init.method, headers, cache: "no-store" };
  if (init.body !== undefined) request.body = JSON.stringify(init.body);
  if (init.signal !== undefined) request.signal = init.signal;
  const response = await fetch(apiPath(path), request);
  if (response.status === 401) {
    dropToken();
    throw new ApiError(401, "unauthorized");
  }
  if (!response.ok) {
    const said = (await response.json().catch(() => ({}))) as { error?: unknown };
    throw new ApiError(response.status, typeof said.error === "string" ? said.error : `HTTP ${response.status}`);
  }
  return (await response.json()) as T;
}

function addrBody(advertiseAddr?: string): { advertiseAddr?: string } {
  return advertiseAddr === undefined ? {} : { advertiseAddr };
}

/** GET /api/swarm */
export function getSwarm(signal?: AbortSignal): Promise<SwarmStatus> {
  return swarmCall<SwarmStatus>("/api/swarm", { method: "GET", signal });
}

/** POST /api/swarm/init */
export function initSwarm(advertiseAddr?: string): Promise<SwarmStatus> {
  return swarmCall<SwarmStatus>("/api/swarm/init", { method: "POST", body: addrBody(advertiseAddr) });
}

/** POST /api/swarm/join */
export function joinSwarm(manager: string, token: string, advertiseAddr?: string): Promise<SwarmStatus> {
  return swarmCall<SwarmStatus>("/api/swarm/join", {
    method: "POST",
    body: { manager, token, ...addrBody(advertiseAddr) },
  });
}

/** POST /api/swarm/leave */
export function leaveSwarm(): Promise<SwarmStatus> {
  return swarmCall<SwarmStatus>("/api/swarm/leave", { method: "POST", body: {} });
}
