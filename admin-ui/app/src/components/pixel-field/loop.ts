/* What keeps the pixel field on a canvas: sizing, colours and the clock,
 * apart from any framework, so the React wrapper (pixel-field.tsx) and
 * LosOS Login's page (standalone.ts) run the same code.
 *
 * The canvas's size is set through CSSOM, which a `style-src 'self'` CSP
 * allows, never a style attribute or a <style> element. It redraws ten
 * times a second while the tab is shown, never while it is hidden, and a
 * still field draws one frame. A change of theme or of the person's
 * colour repaints it in the new colours. */

import { Field, PixelFieldPainter } from "./field";
import { readPalette } from "./palette";

enum Clock {
  /** Frames a second while it moves: the drift is slow, more buys nothing. */
  Fps = 10,
  /** The moment a still field shows. */
  Still = 40,
}

/** Whether the person asked for less motion. */
export function prefersStill(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** Draw the field on `canvas` at `strength` (0 to 1), moving unless `still`,
 *  sized to the window. Returns what stops it. */
export function runPixelField(canvas: HTMLCanvasElement, strength: number, still: boolean): () => void {
  const context = canvas.getContext("2d", { alpha: false });
  if (context === null) return () => {};
  const painter = new PixelFieldPainter();
  let palette = readPalette(context, strength);
  let timer = 0;

  const draw = (seconds: number) => painter.paint(context, palette, seconds);
  const now = () => (still ? Clock.Still : performance.now() / 1000);
  const fit = () => {
    const width = Math.ceil(window.innerWidth / Field.Scale);
    const height = Math.ceil(window.innerHeight / Field.Scale);
    canvas.width = width;
    canvas.height = height;
    canvas.style.width = `${width * Field.Scale}px`;
    canvas.style.height = `${height * Field.Scale}px`;
    // Nearest-neighbour scaling: crisp cells, and in a browser with no GPU
    // a third of the work of a smoothed scale.
    canvas.style.imageRendering = "pixelated";
    painter.resize(width, height);
    draw(now());
  };
  const recolour = () => {
    palette = readPalette(context, strength);
    draw(now());
  };
  // A timer rather than requestAnimationFrame: a frame callback sixty
  // times a second only to skip most of them cost more than the drawing.
  const tick = () => {
    draw(now());
    timer = window.setTimeout(tick, 1000 / Clock.Fps);
  };
  const onVisible = () => {
    window.clearTimeout(timer);
    if (!still && !document.hidden) tick();
  };

  fit();
  onVisible();
  document.addEventListener("visibilitychange", onVisible);
  window.addEventListener("resize", fit);
  const scheme = window.matchMedia("(prefers-color-scheme: dark)");
  scheme.addEventListener("change", recolour);
  const watcher = new MutationObserver(recolour);
  watcher.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme", "data-person-accent", "data-person-pixels"],
  });
  return () => {
    window.clearTimeout(timer);
    document.removeEventListener("visibilitychange", onVisible);
    window.removeEventListener("resize", fit);
    scheme.removeEventListener("change", recolour);
    watcher.disconnect();
  };
}
