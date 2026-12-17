/* Which Matrix rooms looked sensitive, and which ones a person moved to the
 * mode: kept in this browser's localStorage only, never sent to the box.
 * Each entry is scoped to the signed-in person and the room, so two people
 * on one browser never see each other's switches. */

import { CATEGORY_NAMES, type Category } from "../sensitive/detector";
import type { SuperDuperSwitched } from "./api";

/** Where the page keeps what it remembers per room. */
export enum StoredKey {
  Flagged = "losos.sdsmm.flagged.",
  Switched = "losos.sdsmm.switched.",
  Unscoped = "losos.sssm.",
}

export interface SuperDuperStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
  key(index: number): string | null;
  readonly length: number;
}

/** The page event a flag or a switch fires, so composers lock or unlock. */
export enum SdsmmEvent {
  Changed = "losos-sdsmm-room",
}

/** Tells this page's composers that a room was flagged or switched. */
export class RoomChange {
  static announce(): void {
    if (typeof window !== "undefined") window.dispatchEvent(new Event(SdsmmEvent.Changed));
  }
}

function localStorageOrNull(): SuperDuperStorage | null {
  try {
    if (typeof window === "undefined") return null;
    return window.localStorage;
  } catch {
    return null;
  }
}

export function flaggedKey(scope: string): string {
  return `${StoredKey.Flagged}${scope}`;
}

export function switchedKey(scope: string): string {
  return `${StoredKey.Switched}${scope}`;
}

export function isSuperDuperCategory(value: unknown): value is Category {
  return typeof value === "string" && (CATEGORY_NAMES as readonly string[]).includes(value);
}

export function readFlagged(scope: string, storage: SuperDuperStorage | null = localStorageOrNull()): Category | null {
  try {
    const raw = storage?.getItem(flaggedKey(scope)) ?? null;
    return isSuperDuperCategory(raw) ? raw : null;
  } catch {
    return null;
  }
}

export function readSwitched(scope: string, storage: SuperDuperStorage | null = localStorageOrNull()): SuperDuperSwitched | null {
  try {
    const raw = storage?.getItem(switchedKey(scope)) ?? null;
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

export function flagRoom(scope: string, category: Category, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  try {
    if (!isSuperDuperCategory(category)) return;
    if (storage === null) return;
    if (storage.getItem(switchedKey(scope)) !== null) return;
    if (storage.getItem(flaggedKey(scope)) !== null) return;
    storage.setItem(flaggedKey(scope), category);
    RoomChange.announce();
  } catch {
  }
}

export function setSwitched(scope: string, ref: SuperDuperSwitched, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  try {
    storage?.setItem(switchedKey(scope), JSON.stringify(ref));
    storage?.removeItem(flaggedKey(scope));
    RoomChange.announce();
  } catch {
  }
}

/** Drops entries an older page kept per room alone, readable by anyone on this browser. */
export function forgetUnscoped(storage: SuperDuperStorage | null = localStorageOrNull()): void {
  try {
    if (storage === null) return;
    const old: string[] = [];
    for (let index = 0; index < storage.length; index++) {
      const key = storage.key(index);
      if (key?.startsWith(StoredKey.Unscoped)) old.push(key);
    }
    for (const key of old) storage.removeItem(key);
  } catch {
  }
}
