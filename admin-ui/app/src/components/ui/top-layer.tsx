import * as React from "react";
import { createPortal } from "react-dom";
import { useLayer } from "@/components/ui/layer-context";
import { cn } from "@/lib/utils";

const show = (node: HTMLDivElement | null) => {
  if (node !== null && !node.matches(":popover-open")) node.showPopover();
};

/** A box over everything, an open dialog included, placed on the window by
 *  its own `left`, `top` and `bottom`. It is a popover because a dialog's
 *  `scale` would otherwise make `fixed` count from the dialog's corner. */
export function TopLayer({ className, ...props }: React.ComponentPropsWithoutRef<"div">) {
  return createPortal(
    <div ref={show} popover="manual" className={cn("fixed inset-auto m-0 text-ink", className)} {...props} />,
    useLayer() ?? document.body,
  );
}
