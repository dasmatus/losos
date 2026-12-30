/* The field's colours, read from the page itself: `--ground` from
 * the theme (lib/theme.ts), and the signed-in person's colour, which
 * lib/person-accent.ts names in `data-person-pixels` on <html>. That is the
 * colour ticked under Your account, picked or not. With nobody signed in
 * the cells take `--accent`, the box's teal. */

import type { Palette } from "./field";

type Rgb = [number, number, number];

/** A CSS colour as red, green and blue, through the canvas's own parser. */
function toRgb(context: CanvasRenderingContext2D, colour: string, fallback: Rgb): Rgb {
  context.fillStyle = "#000000";
  context.fillStyle = colour;
  const parsed = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(String(context.fillStyle));
  if (parsed === null) return fallback;
  return [parseInt(parsed[1] ?? "0", 16), parseInt(parsed[2] ?? "0", 16), parseInt(parsed[3] ?? "0", 16)];
}

function css([r, g, b]: Rgb): string {
  return `rgb(${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)})`;
}

function toward([r, g, b]: Rgb, [r2, g2, b2]: Rgb, share: number): Rgb {
  return [r + (r2 - r) * share, g + (g2 - g) * share, b + (b2 - b) * share];
}

/** Relative luminance, enough to tell a light ground from a dark one. */
function luminance([r, g, b]: Rgb): number {
  return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
}

/** The palette the page shows now. `strength` scales the cells, for a veil. */
export function readPalette(context: CanvasRenderingContext2D, strength: number): Palette {
  const style = getComputedStyle(document.documentElement);
  const ground = toRgb(context, style.getPropertyValue("--ground").trim(), [10, 14, 18]);
  const person = document.documentElement.dataset["personPixels"];
  const colour = style.getPropertyValue(person === undefined ? "--accent" : `--person-${person}`);
  const accent = toRgb(context, colour.trim(), [72, 179, 192]);
  const light = luminance(ground) > 0.5;
  // On dark the brighter cells lean to white, as the film's stripe does; on
  // light they lean to black, and every cell is quieter.
  const bright = light ? toward(accent, [0, 0, 0], 0.22) : toward(accent, [255, 255, 255], 0.3);
  return {
    ground: css(ground),
    cell: css(accent),
    bright: css(bright),
    strength: strength * (light ? 0.6 : 1),
  };
}
