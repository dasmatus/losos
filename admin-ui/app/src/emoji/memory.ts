/* What the picker remembers in this browser: the emoji picked lately and
 * the skin tone chosen. Chat and LosOS Office are pages of the same
 * origin, so an emoji picked in one is first in the other's picker too.
 * localStorage can throw (private windows, a full quota), and then the
 * picker simply forgets. */

import * as React from "react";

enum Key {
  Recent = "losos.emoji.recent",
  Tone = "losos.emoji.tone",
}

enum Limit {
  Recent = 24,
}

function read(key: Key): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function write(key: Key, value: string): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    return;
  }
  window.dispatchEvent(new StorageEvent("storage", { key }));
}

function subscribe(onChange: () => void): () => void {
  window.addEventListener("storage", onChange);
  return () => window.removeEventListener("storage", onChange);
}

function parseRecent(raw: string | null): string[] {
  try {
    const list: unknown = JSON.parse(raw ?? "[]");
    return Array.isArray(list) ? list.filter((item): item is string => typeof item === "string").slice(0, Limit.Recent) : [];
  } catch {
    return [];
  }
}

/** The latest picks, newest first; the raw string keeps the snapshot stable. */
export function useRecent(): string[] {
  const raw = React.useSyncExternalStore(subscribe, () => read(Key.Recent), () => null);
  return React.useMemo(() => parseRecent(raw), [raw]);
}

export function remember(emoji: string): void {
  const list = parseRecent(read(Key.Recent)).filter((item) => item !== emoji);
  write(Key.Recent, JSON.stringify([emoji, ...list].slice(0, Limit.Recent)));
}

/** 0 for the plain yellow, 1 to 5 for light to dark. */
export function useTone(): [number, (tone: number) => void] {
  const raw = React.useSyncExternalStore(subscribe, () => read(Key.Tone), () => null);
  const tone = Math.min(5, Math.max(0, Number(raw ?? 0) || 0));
  return [tone, (next) => write(Key.Tone, String(next))];
}
