/* Which Matrix rooms looked sensitive, and which ones a person moved to the
 * mode: kept in this browser's localStorage only, never sent to the box. */

import { CATEGORY_NAMES, type Category } from "../sensitive/detector";
import type { SuperDuperSwitched } from "./api";
import { openSuperDuperConversation, openSuperDuperJoin } from "./route";

/** Where the page keeps what it remembers per room. */
export enum StoredKey {
  Flagged = "losos.sssm.flagged.",
  Switched = "losos.sssm.switched.",
}

export interface SuperDuperStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

function localStorageOrNull(): SuperDuperStorage | null {
  try {
    if (typeof window === "undefined") return null;
    return window.localStorage;
  } catch {
    return null;
  }
}

export function flaggedKey(roomId: string): string {
  return `${StoredKey.Flagged}${roomId}`;
}

export function switchedKey(roomId: string): string {
  return `${StoredKey.Switched}${roomId}`;
}

export function isSuperDuperCategory(value: unknown): value is Category {
  return typeof value === "string" && (CATEGORY_NAMES as readonly string[]).includes(value);
}

export function readFlagged(roomId: string, storage: SuperDuperStorage | null = localStorageOrNull()): Category | null {
  try {
    const raw = storage?.getItem(flaggedKey(roomId)) ?? null;
    return isSuperDuperCategory(raw) ? raw : null;
  } catch {
    return null;
  }
}

export function readSwitched(roomId: string, storage: SuperDuperStorage | null = localStorageOrNull()): SuperDuperSwitched | null {
  try {
    const raw = storage?.getItem(switchedKey(roomId)) ?? null;
    if (raw === null || raw === "") return null;
    const parsed: unknown = JSON.parse(raw);
    if (parsed === null || typeof parsed !== "object") return null;
    const value = parsed as { kind?: unknown; id?: unknown; link?: unknown };
    if (value.kind === "invitation" && typeof value.link === "string" && value.link !== "") return { kind: "invitation", link: value.link };
    if ((value.kind === "contact" || value.kind === "group") && typeof value.id === "number" && Number.isInteger(value.id) && value.id >= 0) {
      return { kind: value.kind, id: value.id };
    }
    return null;
  } catch {
    return null;
  }
}

export function flagRoom(roomId: string, category: Category, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  try {
    if (!isSuperDuperCategory(category)) return;
    if (storage === null) return;
    if (storage.getItem(switchedKey(roomId)) !== null) return;
    if (storage.getItem(flaggedKey(roomId)) !== null) return;
    storage.setItem(flaggedKey(roomId), category);
  } catch {
  }
}

export function setSwitched(roomId: string, ref: SuperDuperSwitched, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  try {
    storage?.setItem(switchedKey(roomId), JSON.stringify(ref));
    storage?.removeItem(flaggedKey(roomId));
  } catch {
  }
}

/** Opens the conversation or invitation a room was switched to. */
export function openSwitched(roomId: string, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  const ref = readSwitched(roomId, storage);
  if (ref === null) return;
  if (ref.kind === "invitation") openSuperDuperJoin(ref.link);
  else openSuperDuperConversation(ref);
}
