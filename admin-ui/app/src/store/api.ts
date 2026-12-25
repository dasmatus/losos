/* The app-store backend, typed, in the style of lib/api.ts. */

import { storeInstall, storeInstalled, storeMcps, storeServices, storeShare, storeShareRead, storeShareRevoke, storeShares, storeSkills, storeTemplates, storeUninstall } from "@/graph/box/store";
import type { RequestOptions } from "@/lib/api";
import type {
  StoreInstallRequest,
  StoreInstalled,
  StoreInstalledList,
  StoreList,
  StoreRemoval,
  StoreShare,
  StoreShareList,
  StoreShareRequest,
} from "./types";

/** What a list route is asked with: `again` reads the sources that failed
 *  once more instead of answering with what the box kept. */
type ListOptions = RequestOptions & { again?: boolean };

function anew(again?: boolean): { again?: string } {
  return again === true ? { again: "1" } : {};
}

/** GET /api/store/mcps: external MCP servers, without the tools LosOS
 *  already has. */
export function listStoreMcps({ again, ...options }: ListOptions = {}): Promise<StoreList> {
  return storeMcps<StoreList>(anew(again), options);
}

/** GET /api/store/services: services that can be added to this box. */
export function listStoreServices({ again, ...options }: ListOptions = {}): Promise<StoreList> {
  return storeServices<StoreList>(anew(again), options);
}

/** GET /api/store/skills: skills an assistant can carry. `sources` names
 *  more `owner/repo` trees the box should read too. */
export function listStoreSkills({ sources = "", again, ...options }: ListOptions & { sources?: string } = {}): Promise<StoreList> {
  return storeSkills<StoreList>({ ...anew(again), ...(sources === "" ? {} : { sources }) }, options);
}

/** GET /api/store/templates — LosOS Office templates after national
 *  standards, shipped with the box. */
export function listStoreTemplates({ again: _, ...options }: ListOptions = {}): Promise<StoreList> {
  return storeTemplates<StoreList>(options);
}

/** GET /api/store/installed — everything installed from the store. */
export function listStoreInstalled(options: RequestOptions = {}): Promise<StoreInstalledList> {
  return storeInstalled<StoreInstalledList>(options);
}

/** POST /api/store/install. */
export function installStoreItem(request: StoreInstallRequest, options: RequestOptions = {}): Promise<StoreInstalled> {
  return storeInstall<StoreInstalled>({ input: request }, options);
}

/** DELETE /api/store/installed/{id}. */
export function removeStoreInstalled(id: string, options: RequestOptions = {}): Promise<StoreRemoval> {
  return storeUninstall<StoreRemoval>({ id }, options);
}

/** POST /api/store/share — share a config, privately over Git or as a signed link. */
export function createStoreShare(request: StoreShareRequest, options: RequestOptions = {}): Promise<StoreShare> {
  return storeShare<StoreShare>({ input: request }, options);
}

/** GET /api/store/share/{token}. */
export function getStoreShare(token: string, options: RequestOptions = {}): Promise<StoreShare> {
  return storeShareRead<StoreShare>({ token }, options);
}

/** GET /api/store/shares — everything this box has shared. */
export function listStoreShares(options: RequestOptions = {}): Promise<StoreShareList> {
  return storeShares<StoreShareList>(options);
}

/** DELETE /api/store/share/{token}. */
export function deleteStoreShare(token: string, options: RequestOptions = {}): Promise<{ deleted: boolean }> {
  return storeShareRevoke<{ deleted: boolean }>({ token }, options);
}
