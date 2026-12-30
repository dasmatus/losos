import type * as React from "react";
import { cn } from "@/lib/utils";

export interface RowButtonProps extends React.ComponentPropsWithoutRef<"button"> {
  /** The row that is open or picked: the accent's wash. Say it to a screen
   *  reader too, with `aria-current`, `aria-selected` or `aria-pressed`. */
  current?: boolean;
}

/* A row of a list that is one button: a folder, a note, a message, a job.
 * Full width, words to the left, a wash under the pointer. A button with a
 * frame of its own is Button; a menu's rows are DropdownMenuItem. */
export function RowButton({ className, current = false, type = "button", ...props }: RowButtonProps) {
  return (
    <button
      type={type}
      data-slot="row-button"
      className={cn(
        "flex w-full min-w-0 items-center gap-2 rounded-control px-2 py-1.5 text-left text-[13px] text-ink",
        "outline-none transition-colors duration-150 focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:ring-inset",
        "disabled:cursor-default disabled:opacity-45",
        current ? "bg-accent-wash" : "hover:bg-sunk disabled:hover:bg-transparent",
        className,
      )}
      {...props}
    />
  );
}
