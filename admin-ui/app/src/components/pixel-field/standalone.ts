/* The pixel field behind LosOS Login's own page (backend/src/signon/page/),
 * which has no React: build.ts bundles this to dist/auth/field.js and
 * losos-login serves it at /auth/field.js. The same loop as the admin
 * pages (loop.ts), on a canvas fixed behind everything. Styles go through
 * CSSOM only, as the page's CSP allows. Without this script the page's
 * stylesheet shows the still frame, /auth/pixels.svg. */

import { prefersStill, runPixelField } from "./loop";

function mount(): void {
  const holder = document.createElement("div");
  holder.setAttribute("aria-hidden", "true");
  holder.dataset["pixelField"] = "moving";
  holder.style.position = "fixed";
  holder.style.inset = "0";
  holder.style.zIndex = "-1";
  holder.style.overflow = "hidden";
  holder.style.pointerEvents = "none";
  const canvas = document.createElement("canvas");
  canvas.style.display = "block";
  holder.append(canvas);
  document.body.prepend(holder);

  const query = window.matchMedia("(prefers-reduced-motion: reduce)");
  let stop = () => {};
  const start = () => {
    stop();
    const still = prefersStill();
    holder.dataset["pixelField"] = still ? "still" : "moving";
    stop = runPixelField(canvas, 1, still);
  };
  query.addEventListener("change", start);
  start();
}

if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", mount);
else mount();
