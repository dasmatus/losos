import type * as React from "react";
import { Checkbox } from "@/components/ui/checkbox";
import { cn } from "@/lib/utils";

/* A checkbox and the words that tick it, in one label. `className` styles
 * the label; everything else goes to the checkbox. A setting that applies
 * at once is a SwitchRow (screens/settings/rows.tsx) instead. */
export function CheckboxLabel({ className, children, ...props }: React.ComponentProps<typeof Checkbox>) {
  return (
    <label data-slot="checkbox-label" className={cn("flex w-fit items-start gap-2 text-[13px] text-ink", className)}>
      <Checkbox className="mt-0.5" {...props} />
      <span className="min-w-0">{children}</span>
    </label>
  );
}
