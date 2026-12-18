import * as React from "react";

import { cn } from "@/lib/utils";
import { prefersStill, runPixelField } from "./loop";

/* The pixel field behind a page: the wizard, the sign-in, and the shell when
 * someone picked it as their background under Settings › Look. loop.ts
 * draws it; this follows prefers-reduced-motion, which turns it into one
 * still frame. LosOS Login's page runs the same loop (standalone.ts). */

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
    if (canvas === null) return;
    return runPixelField(canvas, strength, still);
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
