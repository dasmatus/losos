import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "@/App";
import { applyFavicon } from "@/lib/logo";
import { registerServiceWorker } from "@/offline/register";
import { watchInstallPrompt } from "@/offline/install";
import { warmOfflineCache } from "@/offline/warm";
import { startOfflineSync } from "@/offline/db";
import { remembered } from "@/offline/remembered";
import { fetchScreen, prepareScreen } from "@/lib/screens";
import { applyStoredTheme } from "@/lib/theme";
import { applyStoredTvLayout } from "@/lib/tv";
import { forgetDeviceModel } from "@/ai/forget-device-model";
import { OnBox } from "@/telegram/on-box";
/* Sonner's stylesheet, as a file in the bundle: the library would inject it
 * as a <style> element at load, which the appliance CSP (style-src 'self')
 * refuses, so bundler.ts drops that copy and this import is what
 * styles the notification stack on the box.
 * Before index.css, so the house rules there win the cascade. */
import "sonner/dist/styles.css";
import "@/styles/index.css";

/* The theme is already on <html> by now — /theme-boot.js stamped it before
 * the first paint (see build.ts). This second call is the belt to that
 * pair of braces: if the boot script ever fails to load, the app still comes
 * up in the stored theme, one frame late instead of not at all. */
OnBox.start();
applyStoredTheme();
applyStoredTvLayout();
applyFavicon();

registerServiceWorker();
watchInstallPrompt();
warmOfflineCache();
startOfflineSync();
forgetDeviceModel();

// The page's code comes beside the question of who is here, not after it; and
// where someone was signed in before, so do its answers.
void (remembered() === null ? fetchScreen : prepareScreen)(window.location.pathname);

const container = document.getElementById("root");
if (container === null) throw new Error("#root is missing from index.html");

createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
