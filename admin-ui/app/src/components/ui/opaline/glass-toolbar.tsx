/* Vendored from Opaline (https://opaline.buildlab.in/, MIT, deepraj21/opaline
 * @ b40cc2a, registry `glass-toolbar`), with this repo's CSP rewrites: no inline
 * `style` (CSSOM through setCssVar only), imports from ./liquid-glass. */

import * as React from "react";

import { cn } from "@/lib/utils";
import { LiquidGlass } from "./liquid-glass";

/** Floating capsule toolbar, grouping icon actions like iOS 26 toolbars. */
export function GlassToolbar({ className, ...props }: React.ComponentProps<typeof LiquidGlass>) {
  return (
    <LiquidGlass
      role="toolbar"
      data-slot="glass-toolbar"
      className={cn("flex h-13 w-fit items-center gap-0.5 rounded-full px-1.5 text-(--glass-foreground)", className)}
      {...props}
    />
  );
}

export function GlassToolbarButton({
  className,
  active,
  ...props
}: React.ComponentProps<"button"> & { active?: boolean }) {
  return (
    <button
      type="button"
      data-slot="glass-toolbar-button"
      data-active={active ? "" : undefined}
      aria-pressed={active}
      className={cn(
        "grid size-10 cursor-pointer place-items-center rounded-full transition-[background-color,transform] duration-200 outline-none hover:bg-(--glass-highlight) focus-visible:ring-[3px] focus-visible:ring-ring/40 active:scale-90 data-[active]:bg-(--glass-highlight) [&_svg]:size-5",
        className,
      )}
      {...props}
    />
  );
}
