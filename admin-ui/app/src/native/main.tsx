/* The LosOS app's entry (native.html), bundled by scripts/build-native.ts
 * into dist-native/, which src-tauri embeds in the executable. */

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import "@/styles/index.css";
import { applyStoredTheme } from "@/lib/theme";
import { App } from "./App";

applyStoredTheme();

const container = document.getElementById("root");
if (container === null) throw new Error("#root is missing from native.html");
createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
