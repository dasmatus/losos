/* The install progress page: install/index.html loads this. */

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@/styles/index.css";
import { applyFavicon } from "@/lib/logo";
import { applyStoredTheme } from "@/lib/theme";
import { InstallWatchRoot } from "./app";

applyStoredTheme();
applyFavicon();

const container = document.getElementById("install-watch");
if (container === null) throw new Error("#install-watch is missing from install/index.html");

createRoot(container).render(
  <StrictMode>
    <InstallWatchRoot />
  </StrictMode>,
);
