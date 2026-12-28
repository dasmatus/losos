import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { Search } from "@keyline-icons/react";
import { SHORTCUT_ARIA, openPalette } from "./store";

/* The sidebar's search button, which opens the palette: at the right of the
 * sidebar's head, on its rail, and in the title row of a phone's sheet. The
 * handbook renders it as a link to its search page, for a browser that runs
 * no scripts. `label` names it and is its tooltip. */
export function PaletteButton({
  label,
  render,
  className,
  onOpen,
  ...props
}: Omit<useRender.ComponentProps<"button">, "children"> & { label: string; onOpen?: () => void }) {
  return useRender({
    defaultTagName: "button",
    render,
    props: mergeProps<"button">(
      {
        type: render === undefined ? "button" : undefined,
        "aria-label": label,
        "aria-keyshortcuts": SHORTCUT_ARIA,
        "aria-haspopup": "dialog",
        title: label,
        className: cn(
          "ml-auto flex size-8 shrink-0 items-center justify-center rounded-control text-muted",
          "transition-colors duration-150 hover:bg-surface hover:text-ink",
          "focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none",
          "group-data-[collapsible=icon]/sidebar:ml-0",
          className,
        ),
        onClick: () => {
          onOpen?.();
          openPalette();
        },
        children: <KeylineIcon icon={Search} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />,
      },
      props,
    ),
  });
}
