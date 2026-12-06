/* Vendored from Opaline (https://opaline.buildlab.in/, MIT, deepraj21/opaline
 * @ b40cc2a, registry `glass-button`), with this repo's CSP rewrites: no inline
 * `style` (CSSOM through setCssVar only), imports from ./liquid-glass. */

import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";

import { cn, setCssVar } from "@/lib/utils";
import { LiquidGlass } from "./liquid-glass";

const glassButtonVariants = cva(
  "group/glass-button relative inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 rounded-full font-medium tracking-[-0.01em] whitespace-nowrap text-(--glass-foreground) transition-[transform,filter] duration-300 ease-[cubic-bezier(0.34,1.56,0.64,1)] outline-none select-none active:scale-[0.96] focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-[1.15em]",
  {
    variants: {
      variant: {
        default: "",
        prominent: "text-white",
        destructive: "text-white",
      },
      size: {
        sm: "h-9 px-4 text-[13px]",
        default: "h-11 px-5 text-[15px]",
        lg: "h-14 px-7 text-[17px]",
        icon: "size-11",
      },
    },
    defaultVariants: { variant: "default", size: "default" },
  },
);

const tints = {
  default: undefined,
  prominent: "oklch(0.6 0.2 255 / 0.78)",
  destructive: "oklch(0.62 0.22 27 / 0.8)",
} as const;

export type GlassButtonProps = React.ComponentProps<"button"> &
  VariantProps<typeof glassButtonVariants> & { tint?: string };

export function GlassButton({
  className,
  variant = "default",
  size,
  tint,
  children,
  onPointerMove,
  type = "button",
  ...props
}: GlassButtonProps) {
  return (
    <LiquidGlass
      asChild
      data-slot="glass-button"
      tint={tint ?? tints[variant ?? "default"]}
      className={cn(glassButtonVariants({ variant, size }), className)}
    >
      <button
        type={type}
        onPointerMove={(e) => {
          const r = e.currentTarget.getBoundingClientRect();
          setCssVar(e.currentTarget, "--x", `${e.clientX - r.left}px`);
          setCssVar(e.currentTarget, "--y", `${e.clientY - r.top}px`);
          onPointerMove?.(e);
        }}
        {...props}
      >
        {children}
      </button>
    </LiquidGlass>
  );
}

export { glassButtonVariants };
