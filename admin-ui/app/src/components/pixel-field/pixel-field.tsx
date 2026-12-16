import * as React from "react";

import { cn } from "@/lib/utils";
import { Field, PixelFieldPainter } from "./field";
import { readPalette } from "./palette";

/* The pixel field behind a page: the wizard, the sign-in, and the shell when
 * someone picked it as their background under Settings › Look.
 *
 * A canvas, because the admin CSP refuses a runtime <style> and a style
 * attribute; the canvas's size is set through CSSOM, which it allows. It
 * redraws ten times a second while the tab is shown, never while it is
 * hidden, and under prefers-reduced-motion it
 * draws one still frame and stops. A change of theme or of the person's
 * colour repaints it in the new colours. */

enum Clock {
  /** Frames a second while it moves: the drift is slow, more buys nothing. */
  Fps = 10,
  /** The moment a still field shows. */
  Still = 40,
}

function prefersStill(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** The field, fixed to the window behind everything. `strength` from 0 to 1
 *  quiets the cells, for the background's veil. */
export function PixelField({ strength = 1, className }: { strength?: number; className?: string }) {
  const ref = React.useRef<HTMLCanvasElement>(null);
  const [still, setStill] = React.useState(prefersStill);

  React.useEffect(() => {
    const query = window.matchMedia("(prefers-reduced-motion: reduce)");
    const onChange = () => setStill(query.matches);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, []);

  React.useEffect(() => {
    const canvas = ref.current;
    const context = canvas?.getContext("2d", { alpha: false });
    if (canvas === null || context === null || context === undefined) return;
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
      attributeFilter: ["data-theme", "data-person-accent"],
    });
    return () => {
      window.clearTimeout(timer);
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("resize", fit);
      scheme.removeEventListener("change", recolour);
      watcher.disconnect();
    };
  }, [still, strength]);

  return (
    <div
      aria-hidden
      data-pixel-field={still ? "still" : "moving"}
      className={cn("pointer-events-none fixed inset-0 -z-10 overflow-hidden", className)}
    >
      <canvas ref={ref} className="block" />
    </div>
  );
}
