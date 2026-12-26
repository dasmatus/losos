/* Settings › Mesh's Hive section talks to the hive plugin
 * (backend/plugins/hive): the boxes this one is paired with in hivemind,
 * whether the edge moved this box's people to one of them, and pairing.
 * @/lib/api keeps its transport private, so this file carries the three
 * calls with the same token and 401 handling. */

import { ApiError, apiPath, dropToken, getToken } from "@/lib/api";

export interface HivePeer {
  name: string;
  /** The address its link answers on, `ws://<name>:2334`. */
  url: string;
  /** Its key's fingerprint, 64 hex characters. */
  key: string;
  /** The edge has this box's people served there now. */
  moved: boolean;
}

export interface HiveView {
  /** hivemind answered. */
  on: boolean;
  /** This box shares its storage, so it may stand in for a paired box. */
  standby: boolean;
  key: string | null;
  peers: HivePeer[];
}

export async function hiveCall<T>(path: string, init: { method: "GET" | "POST"; body?: unknown; signal?: AbortSignal }): Promise<T> {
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

/** GET /api/hive */
export function getHive(signal?: AbortSignal): Promise<HiveView> {
  return hiveCall<HiveView>("/api/hive", { method: "GET", signal });
}

/** POST /api/hive/code: a code this box shows for ten minutes, once. */
export function showHiveCode(): Promise<{ code: string }> {
  return hiveCall<{ code: string }>("/api/hive/code", { method: "POST" });
}

/** POST /api/hive/pair: the other box's name or address and its code. */
export function pairHive(address: string, code: string): Promise<{ name: string }> {
  return hiveCall<{ name: string }>("/api/hive/pair", { method: "POST", body: { address, code } });
}
