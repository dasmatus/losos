/* LosOS Cloud's own document: cloud/index.html loads this, and nginx serves
 * it at /cloud/ behind LosOS Login (modules/cloud.nix). Its data is the cloud
 * service's API at /cloud/api/graphql (backend/src/cloud/graph.rs). The
 * stylesheets in the same order as src/main.tsx; see src/lab/main.tsx for
 * why the order matters to the shared chunk. */

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { applyFavicon } from "@/lib/logo";
import { registerServiceWorker } from "@/offline/register";
import { watchInstallPrompt } from "@/offline/install";
import { warmOfflineCache } from "@/offline/warm";
import { startOfflineSync } from "@/offline/db";
import { applyStoredTheme } from "@/lib/theme";
import { forgetDeviceModel } from "@/ai/forget-device-model";
import { OnBox } from "@/telegram/on-box";
import "sonner/dist/styles.css";
import "@/styles/index.css";
import { CloudDocument } from "./document";

OnBox.start();
applyStoredTheme();
applyFavicon();
registerServiceWorker();
watchInstallPrompt();
warmOfflineCache();
startOfflineSync();
forgetDeviceModel();

const container = document.getElementById("cloud");
if (container === null) throw new Error("#cloud is missing from cloud/index.html");

createRoot(container).render(
  <StrictMode>
    <CloudDocument />
  </StrictMode>,
);
