import { useSyncExternalStore } from "react";
import type { NotificationAction } from "@/lib/notification-actions";
import {
  emptyHistory,
  type NotificationEntry,
  type NotificationSource,
  type NotificationState,
  type NotificationTone,
  readState,
  Store,
} from "@/lib/notification-record";

export type { NotificationEntry, NotificationSource } from "@/lib/notification-record";

/* The notification centre behind the bell in the sidebar: a durable list in
 * this browser, kept apart from the corner's two toast stacks.
 *
 * The corner is for what is happening now; once a toast has gone it is gone.
 * What a person may need later is recorded here too: an error, what somebody
 * else did, the end of a long job (ui/toast.tsx's `keep`), and never a small
 * change of their own. Records stay until the owner restores or reads them. Dismissing only
 * moves an entry into the Dismissed filter: there is no delete.
 *
 * A plain external store, like lib/theme.ts and ui/corner.ts: the bell and any
 * other part of the shell read one snapshot, while toast.tsx can write it
 * from a plain function outside React. localStorage is the whole persistence
 * story; no daemon or API is involved. */

export interface RecordNotificationInput {
  /** A name for the event itself: every tab that hears of it records it once. */
  id?: string;
  actions?: readonly NotificationAction[];
  title: string;
  description?: string;
  source?: NotificationSource;
  tone?: NotificationTone;
}

let state: NotificationState = emptyHistory;
let loaded = false;
let sequence = 0;
const listeners = new Set<() => void>();

function current(): NotificationState {
  if (!loaded) {
    loaded = true;
    state = readState();
  }
  return state;
}

/** The history with what other tabs added, before this one adds to it. */
function latest(): NotificationState {
  const stored = readState();
  if (stored !== emptyHistory) state = stored;
  return current();
}

function emit(next: NotificationState): void {
  state = next;
  try {
    window.localStorage.setItem(Store.Key, JSON.stringify(next));
  } catch {
    /* Storage can be full or refused; the in-memory list still works. */
  }
  for (const listener of listeners) listener();
}

/** What another tab wrote: every tab of the box shows one history. */
function follow(event: StorageEvent): void {
  if (event.key !== Store.Key) return;
  state = readState();
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  if (listeners.size === 0) window.addEventListener("storage", follow);
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0) window.removeEventListener("storage", follow);
  };
}

/** A stable snapshot for useSyncExternalStore. */
export function getNotificationState(): NotificationState {
  return current();
}

export function getServerNotificationState(): NotificationState {
  return emptyHistory;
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
  const now = latest();
  sequence += 1;
  const id = input.id ?? `notification-${Date.now().toString(36)}-${sequence.toString(36)}`;
  const known = now.entries.find((entry) => entry.id === id);
  if (known !== undefined) return { id, queued: known.queued };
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
    ...(input.actions !== undefined && input.actions.length > 0 ? { actions: input.actions } : {}),
  };
  emit({ ...now, entries: [entry, ...now.entries].slice(0, Store.MaxEntries) });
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
