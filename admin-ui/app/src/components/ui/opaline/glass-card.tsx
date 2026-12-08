/* Vendored from Opaline (https://opaline.buildlab.in/, MIT, deepraj21/opaline
 * @ b40cc2a, registry `glass-card`), with this repo's CSP rewrites: no inline
 * `style` (CSSOM through setCssVar only), imports from ./liquid-glass. */

import * as React from "react";

import { cn } from "@/lib/utils";
import { LiquidGlass, type LiquidGlassProps } from "./liquid-glass";

export function GlassCard({ className, variant = "frosted", ...props }: LiquidGlassProps) {
  return (
    <LiquidGlass
      data-slot="glass-card"
      variant={variant}
      className={cn("flex flex-col gap-5 rounded-[28px] py-6 text-(--glass-foreground)", className)}
      {...props}
    />
  );
}

export function GlassCardHeader({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="glass-card-header" className={cn("grid auto-rows-min items-start gap-1 px-6", className)} {...props} />;
}

export function GlassCardTitle({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="glass-card-title"
      className={cn("text-[17px] leading-tight font-semibold tracking-[-0.02em]", className)}
      {...props}
    />
  );
}

export function GlassCardDescription({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="glass-card-description" className={cn("text-sm opacity-65", className)} {...props} />;
}

export function GlassCardContent({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="glass-card-content" className={cn("px-6", className)} {...props} />;
}

export function GlassCardFooter({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="glass-card-footer" className={cn("flex items-center gap-2 px-6", className)} {...props} />;
}
