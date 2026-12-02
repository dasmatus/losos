import type * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { LoaderCircle } from "@keyline-icons/react";

export interface SpinnerProps extends React.ComponentPropsWithoutRef<"span"> {
  size?: number;
  label?: string;
}

/* shadcn/ui Spinner, on the palette: a spinning line icon with role="status".
 * The label is the only thing a screen reader gets, so it is never empty —
 * unlabelled, it says "Working" in the interface language. */
export function Spinner({ size = 18, label, className, ...props }: SpinnerProps) {
  const t = useT();
  return (
    <span
      role="status"
      data-slot="spinner"
      className={cn("inline-flex items-center", className)}
      {...props}
    >
      <KeylineIcon
        icon={LoaderCircle}
        size={size}
        strokeWidth={1.5}
        color="currentColor"
        className="animate-spin-slow"
        aria-hidden="true"
      />
      <span className="sr-only">{label ?? t("ui.working")}</span>
    </span>
  );
}
