/* The app's own settings, kept on this device only (Matus's call: the
 * Liquid Glass level is not a box setting). One small module so a later
 * move to the box's look settings changes this file and nothing else. */

import { useSyncExternalStore } from "react";

export interface NativeSettings {
  /** The Liquid Glass slider, 0 (clear) to 100 (most blur). */
  glass: number;
  /** The on-device override: false follows the system (Apple's Reduce
   *  Transparency; Apple publishes no API for its Liquid Glass level), true
   *  uses `glass`. */
  glassOverride: boolean;
}

const KEY = "losos-app-settings";
const DEFAULTS: NativeSettings = { glass: 50, glassOverride: false };
const listeners = new Set<() => void>();

function load(): NativeSettings {
  try {
    const raw = globalThis.localStorage?.getItem(KEY);
    const parsed = raw ? (JSON.parse(raw) as Partial<NativeSettings>) : {};
    const glass = Number(parsed.glass);
    // Before the override existed every saved level was one the person set.
    const glassOverride = typeof parsed.glassOverride === "boolean" ? parsed.glassOverride : parsed.glass !== undefined;
    return { glass: Number.isFinite(glass) ? clampGlass(glass) : DEFAULTS.glass, glassOverride };
  } catch {
    return { ...DEFAULTS };
  }
}

let current = load();

export function clampGlass(value: number): number {
  return Math.min(100, Math.max(0, Math.round(value)));
}

export function getSettings(): NativeSettings {
  return current;
}

export function saveSettings(change: Partial<NativeSettings>): void {
  current = { ...current, ...change, glass: clampGlass(change.glass ?? current.glass) };
  try {
    globalThis.localStorage?.setItem(KEY, JSON.stringify(current));
  } catch {
    /* A webview with storage switched off keeps the value for this run. */
  }
  for (const listener of listeners) listener();
}

/** The level in force. Reduce Transparency on Apple means no blur at all,
 *  whatever the slider says; following the system otherwise uses the
 *  system default, 50. */
export function glassLevel(
  settings: NativeSettings,
  system: { apple: boolean; reduceTransparency: boolean },
): number {
  if (system.apple && system.reduceTransparency) return 0;
  return settings.glassOverride ? settings.glass : DEFAULTS.glass;
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useSettings(): NativeSettings {
  return useSyncExternalStore(subscribe, getSettings, getSettings);
}

/** The Liquid Glass level as Opaline optics: the backdrop blur in px and
 *  whether the glass is frosted. 0 is clear glass, 100 is 24 px of frost. */
export function glassOptics(level: number): { blur: number; variant: "clear" | "frosted" } {
  const l = clampGlass(level);
  return { blur: Math.round((l / 100) * 24 * 10) / 10, variant: l === 0 ? "clear" : "frosted" };
}
