/* The app-store backend, typed, in the style of lib/api.ts.
 *
 * Every route speaks JSON under /api/store/. All calls go through ONE
 * transport boundary, `storeTransport`, below, which uses lososd's same-origin
 * API, bearer-token handling and route relay as the rest of the admin pages.
 */

import { ApiError, apiPath, dropToken, getToken, type RequestOptions } from "@/lib/api";
import type {
  StoreInstallRequest,
  StoreInstalled,
  StoreInstalledList,
  StoreList,
  StoreRemoval,
  StoreShare,
  StoreShareList,
  StoreShareRequest,
  StoreTransportRequest,
} from "./types";

// ── The one transport boundary ─────────────────────────────────────────────

async function storeTransport<T>(request: StoreTransportRequest, options: RequestOptions = {}): Promise<T> {
  const headers: Record<string, string> = {};
  if (request.body !== undefined) headers["Content-Type"] = "application/json";
  const bearer = options.token ?? getToken();
  if (bearer !== null) headers["Authorization"] = `Bearer ${bearer}`;

  const init: RequestInit = { method: request.method, headers, cache: "no-store" };
  if (request.body !== undefined) init.body = JSON.stringify(request.body);
  if (options.signal !== undefined) init.signal = options.signal;

  const response = await fetch(apiPath(request.path), init);

  if (response.status === 401) {
    if (options.token === undefined) dropToken();
    throw new ApiError(401, "unauthorized");
  }
  if (!response.ok) {
    throw new ApiError(response.status, await storeErrorMessage(response));
  }

  const body: T = await response.json();
  return body;
}

async function storeErrorMessage(response: Response): Promise<string> {
  try {
    const body: unknown = await response.json();
    if (
      typeof body === "object" &&
      body !== null &&
      "error" in body &&
      typeof body.error === "string" &&
      body.error.length > 0
    ) {
      return body.error;
    }
  } catch {
    /* lososd restarting mid-rebuild answers through nginx, not as JSON */
  }
  return `HTTP ${response.status}`;
}

// ── Routes ─────────────────────────────────────────────────────────────────

/** What a list route is asked with: `again` reads the sources that failed
 *  once more instead of answering with what the box kept. */
type ListOptions = RequestOptions & { again?: boolean };

function listCatalogue(path: string, { again = false, ...options }: ListOptions, query: Record<string, string> = {}): Promise<StoreList> {
  const asked = new URLSearchParams({ ...query, ...(again ? { again: "1" } : {}) }).toString();
  return storeTransport<StoreList>({ method: "GET", path: asked === "" ? path : `${path}?${asked}` }, options);
}

/** GET /api/store/mcps: external MCP servers, without the tools LosOS
 *  already has. */
export function listStoreMcps(options: ListOptions = {}): Promise<StoreList> {
  return listCatalogue("/api/store/mcps", options);
}

/** GET /api/store/services: services that can be added to this box. */
export function listStoreServices(options: ListOptions = {}): Promise<StoreList> {
  return listCatalogue("/api/store/services", options);
}

/** GET /api/store/skills: skills an assistant can carry. `sources` names
 *  more `owner/repo` trees the box should read too. */
export function listStoreSkills({ sources = "", ...options }: ListOptions & { sources?: string } = {}): Promise<StoreList> {
  return listCatalogue("/api/store/skills", options, sources === "" ? {} : { sources });
}

/** GET /api/store/templates — LosOS Office templates after national
 *  standards, shipped with the box. */
export function listStoreTemplates(options: ListOptions = {}): Promise<StoreList> {
  return listCatalogue("/api/store/templates", options);
}

/** GET /api/store/installed — everything installed from the store. */
export function listStoreInstalled(options: RequestOptions = {}): Promise<StoreInstalledList> {
  return storeTransport<StoreInstalledList>({ method: "GET", path: "/api/store/installed" }, options);
}

/** POST /api/store/install. */
export function installStoreItem(request: StoreInstallRequest, options: RequestOptions = {}): Promise<StoreInstalled> {
  return storeTransport<StoreInstalled>({ method: "POST", path: "/api/store/install", body: request }, options);
}

/** DELETE /api/store/installed/{id}. */
export function removeStoreInstalled(id: string, options: RequestOptions = {}): Promise<StoreRemoval> {
  return storeTransport<StoreRemoval>(
    { method: "DELETE", path: `/api/store/installed/${encodeURIComponent(id)}` },
    options,
  );
}

/** POST /api/store/share — share a config, privately over Git or as a signed link. */
export function createStoreShare(request: StoreShareRequest, options: RequestOptions = {}): Promise<StoreShare> {
  return storeTransport<StoreShare>({ method: "POST", path: "/api/store/share", body: request }, options);
}

/** GET /api/store/share/{token}. */
export function getStoreShare(token: string, options: RequestOptions = {}): Promise<StoreShare> {
  return storeTransport<StoreShare>({ method: "GET", path: `/api/store/share/${encodeURIComponent(token)}` }, options);
}

/** GET /api/store/shares — everything this box has shared. */
export function listStoreShares(options: RequestOptions = {}): Promise<StoreShareList> {
  return storeTransport<StoreShareList>({ method: "GET", path: "/api/store/shares" }, options);
}

/** DELETE /api/store/share/{token}. */
export function deleteStoreShare(token: string, options: RequestOptions = {}): Promise<{ deleted: boolean }> {
  return storeTransport<{ deleted: boolean }>(
    { method: "DELETE", path: `/api/store/share/${encodeURIComponent(token)}` },
    options,
  );
}
