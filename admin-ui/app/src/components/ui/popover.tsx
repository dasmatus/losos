import { Popover as PopoverPrimitive } from "@base-ui/react/popover";
import { useLayer } from "@/components/ui/layer-context";
import { popupMotion } from "@/components/ui/motion";
import { cn } from "@/lib/utils";

/* shadcn/ui's Popover from its base registry, on Base UI and the LosOS
 * tokens. Like the menu and the tooltip, the positioner places the popup
 * with CSSOM writes, which the admin CSP allows, and nothing injects a
 * <style> element. Not modal: the page behind keeps scrolling. */

function Popover(props: PopoverPrimitive.Root.Props) {
  return <PopoverPrimitive.Root data-slot="popover" {...props} />;
}

function PopoverTrigger(props: PopoverPrimitive.Trigger.Props) {
  return <PopoverPrimitive.Trigger data-slot="popover-trigger" {...props} />;
}

function PopoverContent({
  className,
  side = "top",
  sideOffset = 6,
  align = "start",
  children,
  ...props
}: PopoverPrimitive.Popup.Props & Pick<PopoverPrimitive.Positioner.Props, "side" | "sideOffset" | "align">) {
  return (
    <PopoverPrimitive.Portal container={useLayer()}>
      <PopoverPrimitive.Positioner side={side} sideOffset={sideOffset} align={align} className="isolate z-50 outline-none">
        <PopoverPrimitive.Popup
          data-slot="popover-content"
          className={cn("rounded-card border border-line bg-surface text-ink shadow-pop outline-none", popupMotion, className)}
          {...props}
        >
          {children}
        </PopoverPrimitive.Popup>
      </PopoverPrimitive.Positioner>
    </PopoverPrimitive.Portal>
  );
}

export { Popover, PopoverTrigger, PopoverContent };
