/* The page the binary cache proxy serves at /stats: cache-stats/index.html
 * loads this, and scripts/build-cache-stats.ts builds it on its own. */
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { applyFavicon } from "@/lib/logo";
import "@/styles/index.css";
import { CacheStats } from "./app";

applyFavicon();

const container = document.getElementById("cache-stats");
if (container === null) throw new Error("#cache-stats is missing from cache-stats/index.html");

createRoot(container).render(
  <StrictMode>
    <CacheStats />
  </StrictMode>,
);
