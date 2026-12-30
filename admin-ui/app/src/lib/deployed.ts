/* The apps and the Store's services on the box: how each is doing and the
 * port of its page (GET /api/services, backend/plugins/services). The Store,
 * the sidebar's pins and the palette read this one list, so they never
 * disagree, and it is asked again only while something on screen shows it. */

import { servicesStatus } from "@/graph/box/apps";
import type { MessageKey } from "./i18n";
import { hasToken, isUnauthorized, type AppRunAs } from "./api";

export type DeployState = "preparing" | "starting" | "running" | "failed" | "stopped" | "removing" | "unknown";

export interface Deployed {
  /** `app:<release>` or `service:<install>`, the key of its pin too. */
  key: string;
  kind: "app" | "service";
  id: string;
  name: string;
  runAs: AppRunAs;
  state: DeployState;
  /** Why it does not run, or why its last change was undone. */
  message: string | null;
  /** The port of its page on the LAN; null when it has none. */
  frontPort: number | null;
}

export interface DeployedList {
  /** Null until the box answered once. */
  readonly rows: readonly Deployed[] | null;
  /** The box's words when it did not answer the last time. */
  readonly failed: string | null;
}

/** How often the list is asked again, in milliseconds. */
export enum Pace {
  /** An answer younger than this is not asked for again. */
  Fresh = 1_000,
  /** While something is installed, started or removed. */
  Settling = 4_000,
  /** A page that lists them is open. */
  Page = 10_000,
  /** Only the sidebar shows them. */
  Sidebar = 30_000,
}

const settling = (row: Deployed): boolean => ["preparing", "starting", "removing"].includes(row.state);

export function stateKey(state: DeployState | "gone"): MessageKey {
  return `deployed.state.${state}`;
}

/** Where it opens on this box, once it runs with a page. Every address of
 *  the box answers on that port, so the page's own host reaches it. */
export function deployedHref(row: Deployed | undefined, hostname = window.location.hostname): string | null {
  if (row === undefined || row.state !== "running" || row.frontPort === null) return null;
  return `http://${hostname}:${String(row.frontPort)}/`;
}

const start: DeployedList = { rows: null, failed: null };
let list = start;
let asking: Promise<void> | null = null;
let timer: number | undefined;
let answered = 0;
const listeners = new Set<() => void>();
const watchers = new Map<symbol, Pace>();

export function getDeployed(): DeployedList {
  return list;
}

export function getServerDeployed(): DeployedList {
  return start;
}

function show(next: DeployedList): void {
  list = next;
  for (const listener of listeners) listener();
}

/** Ask the box now. Two callers at once share one question. */
export function refreshDeployed(): Promise<void> {
  asking ??= (async () => {
    try {
      const { services } = await servicesStatus<{ services?: Deployed[] }>();
      show({ rows: Array.isArray(services) ? services : [], failed: null });
    } catch (error) {
      // The last answer stays on screen beside the words of the refusal.
      if (isUnauthorized(error)) show(start);
      else show({ rows: list.rows, failed: error instanceof Error ? error.message : "" });
    } finally {
      asking = null;
      answered = Date.now();
      plan();
    }
  })();
  return asking;
}

function plan(): void {
  window.clearTimeout(timer);
  if (watchers.size === 0 || document.hidden || !hasToken()) return;
  const pace = list.rows?.some(settling) === true ? Pace.Settling : Math.min(...watchers.values());
  timer = window.setTimeout(() => void refreshDeployed(), pace);
}

function onVisible(): void {
  if (document.hidden) window.clearTimeout(timer);
  else void refreshDeployed();
}

/** Tells `listener` of every change; asks nothing by itself. */
export function subscribeDeployed(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** Keep the list fresh until the returned function is called. */
export function watchDeployed(pace: Pace): () => void {
  const watcher = Symbol("deployed");
  if (watchers.size === 0) document.addEventListener("visibilitychange", onVisible);
  watchers.set(watcher, pace);
  if (Date.now() - answered < Pace.Fresh) plan();
  else void refreshDeployed();
  return () => {
    watchers.delete(watcher);
    if (watchers.size > 0) return;
    window.clearTimeout(timer);
    document.removeEventListener("visibilitychange", onVisible);
  };
}
