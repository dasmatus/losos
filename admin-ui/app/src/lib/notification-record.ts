import { type NotificationAction, readActions } from "@/lib/notification-actions";

/* One event as the notification centre keeps it in this browser's
 * localStorage, and the reading of it back, which trusts nothing there. */

export enum Store {
  /** One key a person, named by lib/notification-owner.ts. */
  Prefix = "losos.notificationCentre.v2.",
  /** The one list everybody on this browser used to share. */
  Shared = "losos.notificationCentre.v1",
  /* Long enough to be a history, short enough not to grow without bound in a
   * browser that stays signed in for months. Only the oldest entries fall off. */
  MaxEntries = 300,
}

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
  /** What can be done about it, drawn as icons on its row. */
  actions?: readonly NotificationAction[];
}

export interface NotificationState {
  entries: readonly NotificationEntry[];
  dnd: boolean;
}

export const emptyHistory: NotificationState = { entries: [], dnd: false };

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
  const actions = readActions(value.actions);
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
    ...(actions.length > 0 ? { actions } : {}),
  };
}

export function readState(owner: string): NotificationState {
  try {
    const raw = window.localStorage.getItem(Store.Prefix + owner);
    if (raw === null) return emptyHistory;
    const parsed: unknown = JSON.parse(raw);
    if (!isRecord(parsed) || !Array.isArray(parsed.entries)) return emptyHistory;
    const entries: NotificationEntry[] = [];
    for (const value of parsed.entries) {
      const entry = readEntry(value);
      if (entry !== null) entries.push(entry);
    }
    entries.sort((a, b) => b.at - a.at);
    return { entries: entries.slice(0, Store.MaxEntries), dnd: parsed.dnd === true };
  } catch {
    /* Private window, a broken old value: start empty rather than fail. */
    return emptyHistory;
  }
}

export function writeState(owner: string, state: NotificationState): void {
  try {
    window.localStorage.setItem(Store.Prefix + owner, JSON.stringify(state));
  } catch {
    /* Storage can be full or refused; the in-memory list still works. */
  }
}

/** The shared list names nobody, so nobody is shown it. */
export function dropSharedHistory(): void {
  try {
    window.localStorage.removeItem(Store.Shared);
  } catch {
    /* Nothing stored. */
  }
}
