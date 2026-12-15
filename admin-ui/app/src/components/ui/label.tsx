import type * as React from "react";
import { HintScopeWords } from "@/components/hint-scope";
import { cn } from "@/lib/utils";

export function Label({ className, ...props }: React.ComponentPropsWithoutRef<"label">) {
  return (
    <label
      data-slot="label"
      className={cn(
        "text-sm leading-snug font-medium text-ink select-none",
        "has-[+:disabled]:text-faint",
        className,
      )}
      {...props}
    />
  );
}

/** The explanation of a label: visually hidden, with a hint mark beside the
 *  label for everyone else (components/hint-scope.tsx). Not a placeholder. */
export function LabelHint(props: React.ComponentPropsWithoutRef<"p">) {
  return <HintScopeWords slot="label-hint" {...props} />;
}
