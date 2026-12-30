/* The pins on the sidebar: what they are, and the store the sidebar, the
 * tiles and the picker share.
 *
 * The list lives on the box (backend/plugins/pins, GET/PUT /api/pins), so a
 * phone and a laptop show the same pins. A pin is a reference, and
 * lib/pin-view.ts is the only place that turns one into an address, always
 * on this box:
 *
 *   tile   an app tile of the Overview      its tile's address (lib/apps.ts)
 *   app    an app the box runs              the port the box opened for it
 *   service a service from the Store        the port the box opened for it
 *   file   a file or folder in LosOS Cloud  /cloud/files?fileid=<id>
 *   repo   a repository on LosOS Repos        /git/<owner>/<name>
 *   issue  an issue of LosOS Repos's tracker  /git/issues/<key>
 *   project a project of the tracker        /git/issues/p/<key>
 *
 * An issue's title and a project's name are not stored with the pin: the
 * store asks LosOS Repos for them as the person who opened the page, so a
 * renamed issue shows its new title and an issue they may not read shows
 * only its key.
 *
 * The store has the shape of lib/look.ts: loaded once a tab holds a token,
 * dropped with it, and every change written to the box first and shown
 * second, so the sidebar never shows a pin the box refused. */

import { getPins, hasToken, isUnauthorized, putPins, subscribeAuth, type Pin } from "./api";
import { getDeployed, refreshDeployed } from "./deployed";
import { trackerIssues } from "@/graph/repos/tracker-issues";
import { trackerHome } from "@/graph/repos/tracker";

export type { Pin };

/** What the box keeps at most, until it says otherwise. */
export const DEFAULT_LIMIT = 24;

/** What makes two pins the same pin; matches `Pin::key` in pins.rs. */
export function pinKey(pin: Pin): string {
  switch (pin.kind) {
    case "tile":
      return `tile:${pin.app}`;
    case "app":
      return `app:${pin.release}`;
    case "service":
      return `service:${pin.install}`;
    case "file":
      return `file:${String(pin.id)}`;
    case "repo":
      return `repo:${pin.owner}/${pin.name}`;
    case "issue":
      return `issue:${pin.key}`;
    case "project":
      return `project:${pin.key}`;
  }
}

const NO_NAMES: ReadonlyMap<string, string> = new Map();

// ── The store ─────────────────────────────────────────────────────────────

export type PinsStatus = "idle" | "loading" | "ready" | "failed";

export interface PinsState {
  readonly status: PinsStatus;
  readonly pins: readonly Pin[];
  readonly limit: number;
  /** Issue titles and project names, by {@link pinKey}. */
  readonly names: ReadonlyMap<string, string>;
}

const EMPTY: PinsState = { status: "idle", pins: [], limit: DEFAULT_LIMIT, names: NO_NAMES };

let state: PinsState = EMPTY;
const listeners = new Set<() => void>();
let inFlight: Promise<void> | null = null;

function set(next: PinsState): void {
  state = next;
  for (const fn of listeners) fn();
}

export function getPinsState(): PinsState {
  return state;
}

export function getServerPinsState(): PinsState {
  return EMPTY;
}

export function subscribePins(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

/** Whether one of the pins opens on a port the box gave it. */
export function pinsOpenPorts(pins: readonly Pin[]): boolean {
  return pins.some((pin) => pin.kind === "app" || pin.kind === "service");
}

/* A pin's name and address are in the list of what runs, so it is read
 * before the first such pin is drawn. */
async function knowDeployed(pins: readonly Pin[]): Promise<void> {
  if (pinsOpenPorts(pins) && getDeployed().rows === null) await refreshDeployed();
}

/* An issue's title and a project's name, from LosOS Repos's tracker as the
 * person on the page. Asked only when there is such a pin; a box without
 * LosOS Repos, or an issue they cannot read, leaves the key alone. */
async function namesFor(pins: readonly Pin[]): Promise<ReadonlyMap<string, string>> {
  const issues = pins.flatMap((pin) => (pin.kind === "issue" ? [pin.key] : []));
  const projects = pins.some((pin) => pin.kind === "project");
  if (issues.length === 0 && !projects) return NO_NAMES;
  const names = new Map<string, string>();
  type Row = Record<string, unknown>;
  const [found, home] = await Promise.all([
    issues.length > 0 ? trackerIssues<Row>({ key: issues.join(",") }, { sessionOnly: true }).catch(() => null) : null,
    projects ? trackerHome<Row>({ sessionOnly: true }).catch(() => null) : null,
  ]);
  for (const row of Array.isArray(found?.["issues"]) ? (found["issues"] as unknown[]) : []) {
    const r = row as Record<string, unknown>;
    if (typeof r["key"] === "string" && typeof r["title"] === "string") names.set(`issue:${r["key"]}`, r["title"]);
  }
  for (const row of Array.isArray(home?.["projects"]) ? (home["projects"] as unknown[]) : []) {
    const r = row as Record<string, unknown>;
    if (typeof r["key"] === "string" && typeof r["name"] === "string") names.set(`project:${r["key"]}`, r["name"]);
  }
  return names;
}

/* What the box sent, kept to the pins this page can read: an older box,
 * or a document from a newer one, is a shorter list rather than a broken
 * sidebar. */
function revive(doc: unknown): { pins: Pin[]; limit: number } {
  const record = typeof doc === "object" && doc !== null ? (doc as Record<string, unknown>) : {};
  const list = Array.isArray(record["pins"]) ? (record["pins"] as unknown[]) : [];
  const pins = list.filter((pin): pin is Pin => {
    if (typeof pin !== "object" || pin === null) return false;
    const p = pin as Record<string, unknown>;
    switch (p["kind"]) {
      case "tile":
        return typeof p["app"] === "string";
      case "app":
        return typeof p["release"] === "string";
      case "service":
        return typeof p["install"] === "string";
      case "file":
        return typeof p["id"] === "number" && typeof p["path"] === "string" && typeof p["folder"] === "boolean";
      case "repo":
        return typeof p["owner"] === "string" && typeof p["name"] === "string";
      case "issue":
      case "project":
        return typeof p["key"] === "string";
      default:
        return false;
    }
  });
  const limit = typeof record["limit"] === "number" && record["limit"] > 0 ? record["limit"] : DEFAULT_LIMIT;
  return { pins, limit };
}

/** Fetch the pins. One request at a time; nothing without a token. */
export function loadPins(): Promise<void> {
  if (inFlight !== null) return inFlight;
  if (!hasToken()) {
    if (state !== EMPTY) set(EMPTY);
    return Promise.resolve();
  }
  set({ ...state, status: "loading" });
  inFlight = (async () => {
    try {
      const doc = revive(await getPins());
      const [names] = await Promise.all([namesFor(doc.pins), knowDeployed(doc.pins)]);
      set({ status: "ready", pins: doc.pins, limit: doc.limit, names });
    } catch (error) {
      set(isUnauthorized(error) ? EMPTY : { ...state, status: "failed" });
    } finally {
      inFlight = null;
    }
  })();
  return inFlight;
}

let following = false;

/** Follow the token, as the look does. Started once, from the shell. */
export function followPins(): void {
  if (following) return;
  following = true;
  subscribeAuth(() => {
    void loadPins();
  });
  void loadPins();
}

/** Replace the list on the box, then here. Throws the box's refusal.
 *  `known` names an issue or project pin the caller has the title of. */
export async function savePins(next: readonly Pin[], known?: ReadonlyMap<string, string>): Promise<void> {
  if (known !== undefined && known.size > 0) set({ ...state, names: new Map([...state.names, ...known]) });
  const doc = revive(await putPins(next));
  await knowDeployed(doc.pins);
  const named = doc.pins.every((pin) => (pin.kind !== "issue" && pin.kind !== "project") || state.names.has(pinKey(pin)));
  const names = named ? state.names : await namesFor(doc.pins);
  set({ status: "ready", pins: doc.pins, limit: doc.limit, names });
}

export function isPinned(pins: readonly Pin[], pin: Pin): boolean {
  const key = pinKey(pin);
  return pins.some((candidate) => pinKey(candidate) === key);
}

/** The list with `pin` added at the end, or taken out if it is there. */
export function toggled(pins: readonly Pin[], pin: Pin): Pin[] {
  const key = pinKey(pin);
  return isPinned(pins, pin) ? pins.filter((p) => pinKey(p) !== key) : [...pins, pin];
}

/** The list with the pin at `key` moved by `delta` places, held at the ends. */
export function moved(pins: readonly Pin[], key: string, delta: number): Pin[] {
  const from = pins.findIndex((pin) => pinKey(pin) === key);
  if (from < 0) return [...pins];
  const to = Math.max(0, Math.min(pins.length - 1, from + delta));
  const next = [...pins];
  const [pin] = next.splice(from, 1);
  if (pin !== undefined) next.splice(to, 0, pin);
  return next;
}

export function togglePin(pin: Pin, name?: string): Promise<void> {
  return savePins(toggled(state.pins, pin), name === undefined ? undefined : new Map([[pinKey(pin), name]]));
}
