import * as React from "react";
/* Which look the app wears. Apple platforms (macOS, iOS, iPadOS) draw only
 * Opaline components; everything else draws the admin SPA's own ui/ set.
 * The resolution is the SPA's (src/lib/web-platform.ts): the override for
 * screenshots and tests, then the webview's user agent. */

import { isApplePlatform, useWebPlatform } from "@/lib/web-platform";

export function useApple(): boolean {
  const platform = useWebPlatform();
  return isApplePlatform(platform) && platform !== "tv";
}

const REDUCED = "(prefers-reduced-transparency: reduce)";

/** The system's Reduce Transparency (the media query WebKit and Chromium
 *  both map it to), live: re-renders when it changes. */
export function useReduceTransparency(): boolean {
  const read = () => globalThis.matchMedia?.(REDUCED).matches ?? false;
  return React.useSyncExternalStore(
    (listener) => {
      const query = globalThis.matchMedia?.(REDUCED);
      query?.addEventListener("change", listener);
      return () => query?.removeEventListener("change", listener);
    },
    read,
    () => false,
  );
}
