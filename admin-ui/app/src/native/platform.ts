/* Which look the app wears. Apple platforms (macOS, iOS, iPadOS) draw only
 * Opaline components; everything else draws the admin SPA's own ui/ set.
 * The resolution is the SPA's (src/lib/web-platform.ts): the override for
 * screenshots and tests, then the webview's user agent. */

import { isApplePlatform, useWebPlatform } from "@/lib/web-platform";

export function useApple(): boolean {
  const platform = useWebPlatform();
  return isApplePlatform(platform) && platform !== "tv";
}
