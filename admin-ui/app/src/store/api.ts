/* The app-store backend, typed, in the style of lib/api.ts.
 *
 * Every route speaks JSON under /api/store/. All calls go through ONE
 * transport boundary, `storeTransport`, below.
 *
 * ═══ FIXTURE BOUNDARY ═══
 * There is no backend for /api/store/* yet. `storeTransport` answers from
 * admin-ui/app/src/store/fixtures.ts. A later phase swaps the body of that
 * one function for real HTTP in the style of lib/api.ts's `call<T>`:
 *
 *   const response = await fetch(apiPath(request.path), { ... });
 *   ...
 *   return (await response.json()) as T;
 *
 * Nothing else in this file changes when that happens. ═══
 */

import type { RequestOptions } from "@/lib/api";
import { answerFixtureRequest } from "./fixtures";
import type {
  StoreInstallRequest,
  StoreInstalled,
  StoreInstalledList,
  StoreList,
  StoreRemoval,
  StoreShare,
  StoreShareRequest,
  StoreTransportRequest,
} from "./types";

// ── The one transport boundary ─────────────────────────────────────────────

async function storeTransport<T>(request: StoreTransportRequest, _options: RequestOptions = {}): Promise<T> {
  // ─── FIXTURE BOUNDARY (replace with real HTTP; see the header) ───
  return answerFixtureRequest(request) as T;
  // ─────────────────────────────────────────────────────────────────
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

/** GET /api/store/skills — skills an assistant can carry. */
export function listStoreSkills(options: RequestOptions = {}): Promise<StoreList> {
  return storeTransport<StoreList>({ method: "GET", path: "/api/store/skills" }, options);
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
