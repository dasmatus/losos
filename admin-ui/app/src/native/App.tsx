/* The app shell: the signed-in box's screens, or Connect when there is none.
 * The Liquid Glass level wraps everything in one LiquidGlassProvider, so
 * every Opaline surface takes its blur from the slider, and the native
 * header (the macOS title bar, the window title elsewhere) follows the
 * screen. */

import * as React from "react";

import { LiquidGlassProvider } from "@/components/ui/opaline/liquid-glass";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { glue, inApp } from "./glue";
import { Note } from "./kit";
import { useApple, useReduceTransparency } from "./platform";
import { glassLevel, glassOptics, useSettings } from "./settings";
import { Connect } from "./screens/Connect";

export function App() {
  const t = useT();
  const apple = useApple();
  const settings = useSettings();
  const glass = glassLevel(settings, { apple, reduceTransparency: useReduceTransparency() });

  React.useEffect(() => {
    if (inApp()) void glue.setGlass(glass).catch(() => {});
  }, [glass]);

  const title = t("native.connect.title");
  React.useEffect(() => {
    document.title = title;
    if (inApp()) void glue.setTitle(title).catch(() => {});
  }, [title]);

  /* On Apple the window is transparent (tauri.conf.json) and macOS's
   * vibrancy sits behind it, so the page lets it through and lays only a
   * light tint of its own on top: something for the glass to bend. */
  React.useEffect(() => {
    document.body.classList.toggle("bg-transparent", apple);
  }, [apple]);

  const optics = glassOptics(glass);

  /* After sign-in the window navigates to the box's own web UI
   * (open_web_ui), so the native side only ever shows Connect. */
  const body = inApp() ? <Connect onSignedIn={() => {}} /> : <Note>{t("native.notApp")}</Note>;

  return (
    /* refraction={0}: Tauri's Apple webview is WebKit, which cannot run
     * Opaline's displacement filter on a backdrop, so the glass there is
     * always Opaline's frosted path, whose blur radius is the slider's. The
     * same setting keeps a Chromium screenshot true to it. */
    <LiquidGlassProvider blur={optics.blur} variant={optics.variant} refraction={0}>
      <main
        className={cn(
          "min-h-dvh",
          apple && "bg-linear-to-br from-accent/25 via-transparent to-crit/15",
        )}
      >
        {/* macOS draws its own title bar over the top of the window
            (titleBarStyle Overlay); this strip keeps content clear of it
            and lets the window be dragged by it. */}
        {apple && <div data-tauri-drag-region className="h-7 w-full" />}
        {body}
      </main>
    </LiquidGlassProvider>
  );
}
