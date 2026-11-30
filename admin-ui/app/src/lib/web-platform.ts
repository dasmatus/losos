import { useMemo } from "react";

/* The web shell's platform, without importing react-native. The companion's
 * `src/mobile/platform.ts` resolves the same names from Platform.OS on a
 * native build; here the only signals are the platform override (the same
 * four sources that module reads) and the user agent. Keeping the DOM tree
 * free of react-native is what lets Bun bundle the admin SPA directly. */

export type WebPlatform =
  | "ios"
  | "android"
  | "web"
  | "windows"
  | "macos"
  | "tv"
  | "visionos";

const PLATFORMS: readonly string[] = [
  "ios",
  "android",
  "web",
  "windows",
  "macos",
  "tv",
  "visionos",
];

function forcedPlatform(): string | undefined {
  let forced: string | undefined;
  try {
    forced = (globalThis as { __LOSOS_FORCE_PLATFORM__?: string }).__LOSOS_FORCE_PLATFORM__;
  } catch {
    forced = undefined;
  }
  if (!forced) {
    try {
      forced = (process as { env?: Record<string, string> } | undefined)?.env?.LOSOS_FORCE_PLATFORM;
    } catch {
      forced = undefined;
    }
  }
  if (!forced) {
    try {
      forced = (globalThis as { window?: { __LOSOS_FORCE_PLATFORM__?: string } }).window?.__LOSOS_FORCE_PLATFORM__;
    } catch {
      forced = undefined;
    }
  }
  if (!forced && typeof window !== "undefined") {
    try {
      forced = new URLSearchParams(window.location.search).get("LOSOS_FORCE_PLATFORM") ?? undefined;
    } catch {
      forced = undefined;
    }
  }
  return forced;
}

function fromUserAgent(): WebPlatform | undefined {
  if (typeof navigator === "undefined") return undefined;
  const ua = navigator.userAgent || "";
  if (/TV|AndroidTV|AppleTV/i.test(ua)) return "tv";
  if (/Vision/i.test(ua)) return "visionos";
  if (/Windows/i.test(ua)) return "windows";
  if (/Android/i.test(ua)) return "android";
  if (/iPhone|iPad|iPod/i.test(ua)) return "ios";
  if (/Mac/i.test(ua)) return "macos";
  return undefined;
}

function resolve(): WebPlatform {
  const forced = forcedPlatform();
  if (forced && PLATFORMS.includes(forced)) return forced as WebPlatform;
  return fromUserAgent() ?? "web";
}

/** Apple platforms wear one bottom bar; other platforms keep their own. */
export function isApplePlatform(platform: WebPlatform): boolean {
  return platform === "ios" || platform === "macos" || platform === "visionos" || platform === "tv";
}

export function useWebPlatform(): WebPlatform {
  return useMemo(resolve, []);
}
