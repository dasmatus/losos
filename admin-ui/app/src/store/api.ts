/* The app-store backend, typed, in the style of lib/api.ts.
 *
 * Every route speaks JSON under /api/store/. All calls go through ONE
 * transport boundary, `storeTransport`, below, which is the same HTTP
 * the rest of the admin UI uses (Bearer token, apiPath for the manage
 * page's box relay).
 */

import { apiPath, ApiError, dropToken, getToken, type RequestOptions } from "@/lib/api";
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
  const path = apiPath(request.path);
  const headers: Record<string, string> = {};
  if (request.body !== undefined) headers["Content-Type"] = "application/json";
  const bearer = options.token ?? getToken();
  if (bearer !== null) headers["Authorization"] = `Bearer ${bearer}`;

  const init: RequestInit = { method: request.method, headers, cache: "no-store" };
  if (request.body !== undefined) init.body = JSON.stringify(request.body);
  if (options.signal !== undefined) init.signal = options.signal;

  const response = await fetch(path, init);

  if (response.status === 401) {
    if (options.token === undefined) dropToken();
    throw new ApiError(401, "unauthorized");
  }

  if (!response.ok) {
    throw new ApiError(response.status, await storeErrorMessage(response));
  }

  return (await response.json()) as T;
}

async function storeErrorMessage(response: Response): Promise<string> {
  try {
    const body = (await response.json()) as { error?: unknown };
    if (typeof body.error === "string" && body.error.length > 0) return body.error;
  } catch {
    /* nginx answers a restart as HTML */
  }
  return `HTTP ${response.status}`;
}

// ── Routes ─────────────────────────────────────────────────────────────────

/** GET /api/store/mcps — external MCP servers, with LosOS's own already-
 *  implemented tools filtered out. */
export function listStoreMcps(options: RequestOptions = {}): Promise<StoreList> {
  return storeTransport<StoreList>({ method: "GET", path: "/api/store/mcps" }, options);
}

/** GET /api/store/services — services that can be added to this system. */
export function listStoreServices(options: RequestOptions = {}): Promise<StoreList> {
  return storeTransport<StoreList>({ method: "GET", path: "/api/store/services" }, options);
}

/** GET /api/store/skills — skills an assistant can carry. `sources` is the
 *  `?sources=` list of extra `owner/repo` trees the box should also read. */
export function listStoreSkills(
  options: RequestOptions & { sources?: string } = {},
): Promise<StoreList> {
  const { sources, ...rest } = options;
  const path =
    sources !== undefined && sources !== ""
      ? `/api/store/skills?sources=${encodeURIComponent(sources)}`
      : "/api/store/skills";
  return storeTransport<StoreList>({ method: "GET", path }, rest);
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
