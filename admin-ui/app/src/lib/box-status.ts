/* Whether this box is answering, and the name it goes by — the same facts
 * the Overview header draws (screens/Home.tsx). One poller, so the sidebar
 * and the homepage cannot disagree.
 *
 * `/api/health` is public and is the liveness check. The name comes from
 * `losos.hostName` (`GET /api/settings`) once someone is signed in, else
 * from the address bar when that is a .local name, never from a raw IP. */

import * as React from "react";
import {
  getHealth,
  getSettings,
  hasToken,
  isAbort,
  subscribeAuth,
  type SettingsResponse,
} from "@/lib/api";
import { t as translate, type MessageKey } from "@/lib/i18n";
import { useLocale } from "@/lib/i18n-react";

export type BoxHealth = "unknown" | "ok" | "down";

export function healthDot(health: BoxHealth): "ok" | "crit" | "pending" {
  if (health === "ok") return "ok";
  if (health === "down") return "crit";
  return "pending";
}

export function healthWord(health: BoxHealth): MessageKey {
  if (health === "ok") return "home.header.answering";
  if (health === "down") return "home.header.notAnswering";
  return "home.header.checking";
}

/** A hostname that is an IPv4 or IPv6 address, not a box name. */
export function isAddress(host: string): boolean {
  if (host.includes(":")) return true;
  return /^(?:\d{1,3}\.){3}\d{1,3}$/.test(host);
}

/** The name to print: settings first, then a .local host, never an IP.
 *  Empty when nothing honest is known yet — the UI falls back to "this box". */
export function displayBoxName(settingsName: string | null | undefined, hostname: string): string {
  const fromSettings = settingsName?.trim() ?? "";
  if (fromSettings !== "") return fromSettings;
  const host = hostname.trim().toLowerCase();
  if (host.endsWith(".local")) {
    const name = hostname.trim().slice(0, -".local".length);
    if (name !== "") return name;
  }
  if (host === "" || isAddress(host)) return "";
  return hostname.trim();
}

function browserHostName(): string {
  try {
    return window.location.hostname;
  } catch {
    return "";
  }
}

const HEALTH_PERIOD_MS = 60_000;

let health: BoxHealth = "unknown";
const healthListeners = new Set<() => void>();
let healthStarted = false;
let healthTimer: ReturnType<typeof setTimeout> | null = null;
let healthController: AbortController | null = null;

function emitHealth(): void {
  for (const listener of healthListeners) listener();
}

async function checkHealth(): Promise<void> {
  healthTimer = null;
  if (typeof document !== "undefined" && document.visibilityState === "hidden") {
    healthTimer = setTimeout(() => void checkHealth(), HEALTH_PERIOD_MS);
    return;
  }
  try {
    const { ok } = await getHealth({ signal: healthController?.signal });
    health = ok ? "ok" : "down";
  } catch (error) {
    if (!isAbort(error)) health = "down";
  }
  emitHealth();
  healthTimer = setTimeout(() => void checkHealth(), HEALTH_PERIOD_MS);
}

function onHealthVisible(): void {
  if (document.visibilityState !== "visible" || healthTimer === null) return;
  clearTimeout(healthTimer);
  healthTimer = null;
  void checkHealth();
}

function startHealth(): void {
  if (healthStarted) return;
  healthStarted = true;
  healthController = new AbortController();
  if (typeof document !== "undefined") {
    document.addEventListener("visibilitychange", onHealthVisible);
  }
  void checkHealth();
}

function subscribeHealth(listener: () => void): () => void {
  healthListeners.add(listener);
  startHealth();
  return () => {
    healthListeners.delete(listener);
  };
}

/** Live `/api/health`, shared with Overview. */
export function useBoxHealth(): BoxHealth {
  return React.useSyncExternalStore(subscribeHealth, () => health, () => "unknown");
}

let settingsName: string | null = null;
const nameListeners = new Set<() => void>();
let nameWatching = false;

function emitName(): void {
  for (const listener of nameListeners) listener();
}

function readSettingsName(settings: SettingsResponse): void {
  const next = settings.hostName?.trim() || null;
  if (next === settingsName) return;
  settingsName = next;
  emitName();
}

function watchName(): void {
  if (nameWatching) return;
  nameWatching = true;
  const pull = (): void => {
    if (!hasToken()) {
      if (settingsName !== null) {
        settingsName = null;
        emitName();
      }
      return;
    }
    const controller = new AbortController();
    void getSettings({ signal: controller.signal }).then(readSettingsName, () => {
      /* leave the last name; a 401 drops the token and the next pull clears */
    });
  };
  subscribeAuth(() => {
    pull();
  });
  pull();
}

function subscribeName(listener: () => void): () => void {
  nameListeners.add(listener);
  watchName();
  return () => {
    nameListeners.delete(listener);
  };
}

/** The box's own name, as Overview prints it. */
export function useBoxName(): string {
  useLocale();
  const saved = React.useSyncExternalStore(subscribeName, () => settingsName, () => null);
  const hostname = React.useMemo(() => browserHostName(), []);
  const name = displayBoxName(saved, hostname);
  return name === "" ? translate("home.header.thisBox") : name;
}
