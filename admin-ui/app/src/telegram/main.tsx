/* The LosOS app inside Telegram (telegram.html), bundled by
 * scripts/build-telegram.ts for https://losos.dasmat.us/telegram/. The
 * screens are the app's own (src/native); commands.ts answers them here,
 * where Tauri does in the app. */

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import "@/styles/index.css";
import { App } from "@/native/App";
import { applyStoredTheme } from "@/lib/theme";
import { Bridge } from "./bridge";
import { Commands } from "./commands";
import { Launch } from "./launch";
import { Look } from "./look";

applyStoredTheme();
const bridge = new Bridge();
const launch = Launch.read();
if (bridge.present && launch.platform !== null) {
  new Commands(bridge, launch).install();
  bridge.post("web_app_ready");
  bridge.post("web_app_expand");
  // A page scrolled down must not close the app.
  bridge.post("web_app_setup_swipe_behavior", { allow_vertical_swipe: false });
  new Look(bridge, ".wizard-page").follow();
}

const container = document.getElementById("root");
if (container === null) throw new Error("#root is missing from telegram.html");
createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
