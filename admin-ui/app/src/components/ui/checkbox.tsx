import * as React from "react";
import { Check, Minus } from "@keyline-icons/react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";

/* A checkbox on the palette, over a native input, so forms, labels, the
 * keyboard and a shift-click's `nativeEvent` work as the browser has them.
 * The browser's own box is grey in the dark theme whatever `accent-color`
 * says; this one is a well with the accent's fill once it is ticked. */
export function Checkbox({
  className,
  indeterminate = false,
  ...props
}: Omit<React.ComponentPropsWithoutRef<"input">, "type"> & {
  /** Some of what it stands for is ticked: a dash. */
  indeterminate?: boolean;
}) {
  const input = React.useRef<HTMLInputElement>(null);
  React.useEffect(() => {
    if (input.current !== null) input.current.indeterminate = indeterminate;
  }, [indeterminate]);
  return (
    <span data-slot="checkbox" className={cn("relative inline-grid size-4 shrink-0 place-items-center align-middle", className)}>
      <input
        ref={input}
        type="checkbox"
        role="checkbox"
        className={cn(
          "peer size-4 cursor-pointer appearance-none rounded-[4px] border border-faint bg-sunk",
          "transition-[background-color,border-color] duration-150 ease-snap hover:border-accent",
          "checked:border-accent checked:bg-accent indeterminate:border-accent indeterminate:bg-accent",
          "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
          "disabled:cursor-default disabled:opacity-45",
        )}
        {...props}
      />
      <KeylineIcon
        icon={indeterminate ? Minus : Check}
        size={12}
        strokeWidth={2.5}
        color="currentColor"
        className="pointer-events-none absolute text-surface opacity-0 transition-opacity duration-150 peer-checked:opacity-100 peer-indeterminate:opacity-100"
        aria-hidden="true"
      />
    </span>
  );
}
