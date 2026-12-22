/* The names of a person's LosOS Chat conversations, for the search at the
 * top of the sidebar. The chat page writes them down as they change, since
 * the Matrix client runs on that page alone; every other page reads them.
 * Names only, never a message, in this browser, gone at sign-out. */

import { onForgetOfflineData } from "@/offline/wipe";

export interface Conversation {
  id: string;
  name: string;
  /** Whom a direct conversation is with. */
  person: string | null;
  invite: boolean;
}

enum Key {
  Prefix = "losos-chat-conversations:",
}

const listeners = new Set<() => void>();
const kept = new Map<string, string>();

function read(person: string): string {
  const here = kept.get(person);
  if (here !== undefined) return here;
  let text = "";
  try {
    text = localStorage.getItem(Key.Prefix + person) ?? "";
  } catch {
    /* no storage: only what this page wrote down itself */
  }
  kept.set(person, text);
  return text;
}

function isConversation(value: unknown): value is Conversation {
  if (typeof value !== "object" || value === null) return false;
  const row = value as Record<string, unknown>;
  return typeof row["id"] === "string" && typeof row["name"] === "string" && typeof row["invite"] === "boolean" && (row["person"] === null || typeof row["person"] === "string");
}

export function conversationsOf(person: string): Conversation[] {
  try {
    const rows: unknown = JSON.parse(read(person) || "[]");
    return Array.isArray(rows) ? rows.filter(isConversation) : [];
  } catch {
    return [];
  }
}

export function keepConversations(person: string, rows: readonly Conversation[]): void {
  const text = JSON.stringify(rows);
  if (read(person) === text) return;
  kept.set(person, text);
  try {
    localStorage.setItem(Key.Prefix + person, text);
  } catch {
    /* no storage: the search finds them on this page only */
  }
  for (const listener of listeners) listener();
}

export function subscribeConversations(listener: () => void): () => void {
  listeners.add(listener);
  // Another tab's chat page wrote them down: read again.
  const onStorage = (event: StorageEvent): void => {
    if (event.key !== null && !event.key.startsWith(Key.Prefix)) return;
    kept.clear();
    listener();
  };
  window.addEventListener("storage", onStorage);
  return () => {
    listeners.delete(listener);
    window.removeEventListener("storage", onStorage);
  };
}

/** The list as it is written down, for useSyncExternalStore to compare. */
export function conversationsText(person: string): string {
  return read(person);
}

onForgetOfflineData(async () => {
  kept.clear();
  for (const key of Object.keys(localStorage)) if (key.startsWith(Key.Prefix)) localStorage.removeItem(key);
});
