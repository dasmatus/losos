import { cn } from "@/lib/utils";

/* How a list of choices looks, wherever it opens: the dropdown menu
 * (dropdown-menu.tsx) and what a text field suggests (suggest-input.tsx). */

export const menuPanel = cn(
  "rounded-card border border-line bg-surface p-1 text-[13px] text-ink shadow-pop outline-none",
  "origin-(--transform-origin) transition-[opacity,scale] duration-100 ease-out",
  "data-starting-style:scale-95 data-starting-style:opacity-0 data-ending-style:scale-95 data-ending-style:opacity-0",
);

export const menuRow = cn(
  "flex cursor-default items-center gap-2 rounded-control px-2.5 py-1.5 outline-none select-none",
  "data-highlighted:bg-sunk data-disabled:pointer-events-none data-disabled:opacity-50",
);
