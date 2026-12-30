import { Tooltip as TooltipPrimitive } from "@base-ui/react/tooltip";
import { useLayer } from "@/components/ui/layer-context";
import { popupMotion } from "@/components/ui/motion";
import { cn } from "@/lib/utils";

/* shadcn/ui's Tooltip from its base registry, on Base UI and the LosOS
 * tokens. The positioner places the popup with CSSOM writes (a React style
 * prop), which the admin CSP allows; nothing here injects a <style>
 * element. Touch devices get no tooltip, by Base UI's design: anything a
 * tooltip says must also be in the trigger's accessible name. */

function TooltipProvider({ delay = 0, ...props }: TooltipPrimitive.Provider.Props) {
  return <TooltipPrimitive.Provider data-slot="tooltip-provider" delay={delay} {...props} />;
}

function Tooltip(props: TooltipPrimitive.Root.Props) {
  return <TooltipPrimitive.Root data-slot="tooltip" {...props} />;
}

function TooltipTrigger(props: TooltipPrimitive.Trigger.Props) {
  return <TooltipPrimitive.Trigger data-slot="tooltip-trigger" {...props} />;
}

function TooltipContent({
  className,
  side = "top",
  sideOffset = 6,
  align = "center",
  alignOffset = 0,
  children,
  ...props
}: TooltipPrimitive.Popup.Props &
  Pick<TooltipPrimitive.Positioner.Props, "side" | "sideOffset" | "align" | "alignOffset">) {
  return (
    <TooltipPrimitive.Portal container={useLayer()}>
      <TooltipPrimitive.Positioner
        side={side}
        sideOffset={sideOffset}
        align={align}
        alignOffset={alignOffset}
        className="isolate z-50"
      >
        <TooltipPrimitive.Popup
          data-slot="tooltip-content"
          className={cn(
            "w-fit rounded-control bg-ink px-2 py-1 text-[12px] leading-snug text-surface shadow-md",
            popupMotion,
            className,
          )}
          {...props}
        >
          {children}
        </TooltipPrimitive.Popup>
      </TooltipPrimitive.Positioner>
    </TooltipPrimitive.Portal>
  );
}

export { Tooltip, TooltipTrigger, TooltipContent, TooltipProvider };
