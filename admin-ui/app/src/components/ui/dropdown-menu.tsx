import type * as React from "react";
import { Menu as MenuPrimitive } from "@base-ui/react/menu";
import { useLayer } from "@/components/ui/layer-context";
import { menuPanel, menuRow } from "@/components/ui/menu-look";
import { cn } from "@/lib/utils";

/* shadcn/ui's Dropdown Menu from its base registry, on Base UI and the
 * LosOS tokens. Like the tooltip, the positioner places the popup with
 * CSSOM writes, which the admin CSP allows, and nothing injects a <style>
 * element. Not modal: the page behind keeps scrolling and needs no lock. */

function DropdownMenu({ modal = false, ...props }: MenuPrimitive.Root.Props) {
  return <MenuPrimitive.Root data-slot="dropdown-menu" modal={modal} {...props} />;
}

function DropdownMenuTrigger(props: MenuPrimitive.Trigger.Props) {
  return <MenuPrimitive.Trigger data-slot="dropdown-menu-trigger" {...props} />;
}

function DropdownMenuContent({
  className,
  side = "bottom",
  sideOffset = 4,
  align = "start",
  children,
  ...props
}: MenuPrimitive.Popup.Props & Pick<MenuPrimitive.Positioner.Props, "side" | "sideOffset" | "align">) {
  return (
    <MenuPrimitive.Portal container={useLayer()}>
      <MenuPrimitive.Positioner side={side} sideOffset={sideOffset} align={align} className="isolate z-50 outline-none">
        <MenuPrimitive.Popup
          data-slot="dropdown-menu-content"
          className={cn(menuPanel, "min-w-[12rem]", className)}
          {...props}
        >
          {children}
        </MenuPrimitive.Popup>
      </MenuPrimitive.Positioner>
    </MenuPrimitive.Portal>
  );
}

function DropdownMenuItem({ className, ...props }: MenuPrimitive.Item.Props) {
  return (
    <MenuPrimitive.Item
      data-slot="dropdown-menu-item"
      className={cn(menuRow, className)}
      {...props}
    />
  );
}

function DropdownMenuSeparator({ className, ...props }: MenuPrimitive.Separator.Props) {
  return <MenuPrimitive.Separator data-slot="dropdown-menu-separator" className={cn("-mx-1 my-1 h-px bg-hair", className)} {...props} />;
}

function DropdownMenuLabel({ className, ...props }: React.ComponentPropsWithoutRef<"div">) {
  return <div data-slot="dropdown-menu-label" className={cn("px-2.5 pt-1.5 pb-1 text-[11px] font-semibold tracking-[0.07em] text-ink uppercase", className)} {...props} />;
}

export { DropdownMenu, DropdownMenuTrigger, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuLabel };
