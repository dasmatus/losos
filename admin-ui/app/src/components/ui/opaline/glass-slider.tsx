/* Vendored from Opaline (https://opaline.buildlab.in/, MIT, deepraj21/opaline
 * @ b40cc2a, registry `glass-slider`), rebuilt on a native <input
 * type="range"> instead of radix-ui's Slider: no new dependency, the
 * browser's own keyboard and screen-reader behaviour, and one value. The
 * glass thumb and the filled range follow the value through CSS custom
 * properties set with setCssVar (CSSOM), never an inline `style`. */

import * as React from "react";

import { cn, setCssVar } from "@/lib/utils";
import { LiquidGlass } from "./liquid-glass";

export type GlassSliderProps = Omit<React.ComponentProps<"input">, "type" | "value" | "onChange" | "min" | "max"> & {
  value: number;
  min?: number;
  max?: number;
  onValueChange: (value: number) => void;
};

export function GlassSlider({ className, value, min = 0, max = 100, onValueChange, ...props }: GlassSliderProps) {
  const root = React.useRef<HTMLDivElement>(null);
  const share = max > min ? Math.min(1, Math.max(0, (value - min) / (max - min))) : 0;
  React.useLayoutEffect(() => {
    setCssVar(root.current, "--glass-slider-share", String(share));
  }, [share]);

  return (
    <div
      ref={root}
      data-slot="glass-slider"
      className={cn("group/slider relative flex h-10 w-full touch-none items-center select-none has-[input:disabled]:opacity-50", className)}
    >
      <div className="pointer-events-none relative h-1.5 w-full overflow-hidden rounded-full bg-[oklch(0.5_0.01_286/0.22)] dark:bg-[oklch(1_0_0/0.16)]">
        <div className="absolute w-[calc(var(--glass-slider-share,0)*100%)] inset-y-0 left-0 rounded-full bg-[oklch(0.62_0.19_255)]" />
      </div>
      <LiquidGlass
        data-slot="glass-slider-thumb"
        bezel={10}
        thickness={2.1}
        className="pointer-events-none absolute left-[calc(var(--glass-slider-share,0)*(100%_-_2.5rem))] top-1/2 block h-6 w-10 -translate-y-1/2 rounded-full transition-transform duration-300 ease-[cubic-bezier(0.34,1.45,0.64,1)] group-active/slider:scale-[1.45] group-has-[input:focus-visible]/slider:ring-[3px] group-has-[input:focus-visible]/slider:ring-ring/40"
      >
        <span className="absolute inset-0 rounded-full bg-white shadow-[0_2px_8px_rgb(0_0_0/0.18)] transition-opacity duration-300 group-active/slider:opacity-0" />
      </LiquidGlass>
      <input
        type="range"
        min={min}
        max={max}
        value={value}
        onChange={(e) => onValueChange(Number(e.currentTarget.value))}
        className="absolute inset-0 h-full w-full cursor-grab opacity-0 active:cursor-grabbing"
        {...props}
      />
    </div>
  );
}
