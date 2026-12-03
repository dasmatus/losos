import { useSyncExternalStore } from "react";

/* The notification centre behind the bell in the sidebar: a durable list in
 * this browser, kept apart from the corner's two toast stacks.
 *
 * The corner is for what is happening now; once a toast has gone it is gone.
 * That is fine for "changes applied" and useless for "I swiped that away by
 * accident". So every event the house toast API raises is recorded here too,
 * and records stay until the owner restores or reads them. Dismissing only
 * moves an entry into the Dismissed filter: there is no delete.
 *
 * A plain external store, like lib/theme.ts and ui/corner.ts: the bell and any
 * other part of the shell read one snapshot, while toast.tsx can write it
 * from a plain function outside React. localStorage is the whole persistence
 * story; no daemon or API is involved. */

const KEY = "losos.notificationCentre.v1";
/* Long enough to be a history, short enough not to grow without bound in a
 * browser that stays signed in for months. Only the oldest entries fall off. */
const MAX_ENTRIES = 300;

export type NotificationSource = "assistant" | "person" | "system";
export type NotificationTone = "info" | "success" | "error";

export interface NotificationEntry {
  id: string;
  title: string;
  description?: string;
  source: NotificationSource;
  tone: NotificationTone;
  at: number;
  read: boolean;
  dismissed: boolean;
  /** Recorded while Do not disturb was on, so no toast was raised for it. */
  queued: boolean;
}

export interface NotificationState {
  entries: readonly NotificationEntry[];
  dnd: boolean;
}

export interface RecordNotificationInput {
  title: string;
  description?: string;
  source?: NotificationSource;
  tone?: NotificationTone;
}

export type NotificationBucket = "today" | "yesterday" | "earlier";

const EMPTY: NotificationState = { entries: [], dnd: false };

let state: NotificationState = EMPTY;
let loaded = false;
let sequence = 0;
const listeners = new Set<() => void>();

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isSource(value: unknown): value is NotificationSource {
  return value === "assistant" || value === "person" || value === "system";
}

function isTone(value: unknown): value is NotificationTone {
  return value === "info" || value === "success" || value === "error";
}

function readEntry(value: unknown): NotificationEntry | null {
  if (!isRecord(value)) return null;
  if (
    typeof value.id !== "string" ||
    typeof value.title !== "string" ||
    !isSource(value.source) ||
    !isTone(value.tone) ||
    typeof value.at !== "number" ||
    !Number.isFinite(value.at) ||
    value.read !== true && value.read !== false ||
    value.dismissed !== true && value.dismissed !== false ||
    value.queued !== true && value.queued !== false
  ) {
    return null;
  }
  const description = typeof value.description === "string" ? value.description : undefined;
  return {
    id: value.id,
    title: value.title,
    ...(description !== undefined ? { description } : {}),
    source: value.source,
    tone: value.tone,
    at: value.at,
    read: value.read,
    dismissed: value.dismissed,
    queued: value.queued,
  };
}

function readState(): NotificationState {
  try {
    const raw = window.localStorage.getItem(KEY);
    if (raw === null) return EMPTY;
    const parsed: unknown = JSON.parse(raw);
    if (!isRecord(parsed) || !Array.isArray(parsed.entries)) return EMPTY;
    const entries: NotificationEntry[] = [];
    for (const value of parsed.entries) {
      const entry = readEntry(value);
      if (entry !== null) entries.push(entry);
    }
    entries.sort((a, b) => b.at - a.at);
    return { entries: entries.slice(0, MAX_ENTRIES), dnd: parsed.dnd === true };
  } catch {
    /* Private window, a broken old value: start empty rather than fail. */
    return EMPTY;
  }
}

function current(): NotificationState {
  if (!loaded) {
    loaded = true;
    state = readState();
  }
  return state;
}

function emit(next: NotificationState): void {
  state = next;
  try {
    window.localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    /* Storage can be full or refused; the in-memory list still works. */
  }
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** A stable snapshot for useSyncExternalStore. */
export function getNotificationState(): NotificationState {
  return current();
}

export function getServerNotificationState(): NotificationState {
  return EMPTY;
}

export function useNotificationState(): NotificationState {
  return useSyncExternalStore(subscribe, getNotificationState, getServerNotificationState);
}

function getDoNotDisturb(): boolean {
  return current().dnd;
}

export function useDoNotDisturb(): boolean {
  return useSyncExternalStore(subscribe, getDoNotDisturb, () => false);
}

/** Record an event. `queued` in the answer says the corner was skipped. */
export function recordNotification(input: RecordNotificationInput): { id: string; queued: boolean } {
  const now = current();
  sequence += 1;
  const id = `notification-${Date.now().toString(36)}-${sequence.toString(36)}`;
  const entry: NotificationEntry = {
    id,
    title: input.title,
    ...(input.description !== undefined && input.description.length > 0 ? { description: input.description } : {}),
    source: input.source ?? "system",
    tone: input.tone ?? "info",
    at: Date.now(),
    read: false,
    dismissed: false,
    queued: now.dnd,
  };
  emit({ ...now, entries: [entry, ...now.entries].slice(0, MAX_ENTRIES) });
  return { id, queued: entry.queued };
}

export function setDoNotDisturb(on: boolean): void {
  const now = current();
  if (now.dnd === on) return;
  emit({ ...now, dnd: on });
}

function change(id: string, update: (entry: NotificationEntry) => NotificationEntry): void {
  const now = current();
  if (!now.entries.some((entry) => entry.id === id)) return;
  emit({ ...now, entries: now.entries.map((entry) => (entry.id === id ? update(entry) : entry)) });
}

export function markNotificationRead(id: string): void {
  change(id, (entry) => ({ ...entry, read: true }));
}

export function markAllNotificationsRead(): void {
  const now = current();
  if (now.entries.every((entry) => entry.read)) return;
  emit({ ...now, entries: now.entries.map((entry) => ({ ...entry, read: true })) });
}

export function dismissNotification(id: string): void {
  change(id, (entry) => ({ ...entry, dismissed: true, read: true }));
}

/** Dismissed entries come back unread: that is what restoring one means. */
export function restoreNotification(id: string): void {
  change(id, (entry) => ({ ...entry, dismissed: false, read: false }));
}

export function unreadCount(state: NotificationState = current()): number {
  return state.entries.filter((entry) => !entry.dismissed && !entry.read).length;
}

/** Local-day groups, so "Today" follows the owner's clock rather than UTC. */
export function bucketFor(at: number, now: number): NotificationBucket {
  const midnight = (value: number): number => {
    const date = new Date(value);
    date.setHours(0, 0, 0, 0);
    return date.getTime();
  };
  const today = midnight(now);
  if (at >= today) return "today";
  const yesterday = new Date(today);
  yesterday.setDate(yesterday.getDate() - 1);
  if (at >= yesterday.getTime()) return "yesterday";
  return "earlier";
}
