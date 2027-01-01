/* One square button of the tool bar or a panel's header: an icon, its name
 * and key in a tooltip at the pointer (components/hint.tsx), pressed while
 * its tool is the one in hand. */

import type * as React from "react";
import { Hint } from "@/components/hint";
import { Kbd } from "@/components/ui/kbd";
import { Button } from "@/components/ui/button";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { cn } from "@/lib/utils";

export function ToolButton({
  icon,
  label,
  keys,
  active,
  quiet,
  disabled,
  onClick,
  testId,
  ...rest
}: {
  icon: IconComponent;
  label: string;
  keys?: string;
  active?: boolean;
  /** Pressed reads as a light fill, for a panel's show and hide. */
  quiet?: boolean;
  disabled?: boolean;
  onClick?: () => void;
  testId?: string;
} & Omit<React.ComponentPropsWithoutRef<"button">, "onClick">) {
  const words = (
    <span className="inline-flex items-center gap-2">
      {label}
      {keys && <Kbd>{keys}</Kbd>}
    </span>
  );
  return (
    <Hint text={words} silent forward>
      <Button
        variant="ghost"
        size="icon-sm"
        className={cn("text-ink", active && (quiet ? "bg-sunk" : "bg-accent text-surface hover:bg-accent hover:text-surface"))}
        aria-label={label}
        aria-pressed={active}
        disabled={disabled}
        data-testid={testId}
        onClick={onClick}
        {...rest}
      >
        <KeylineIcon icon={icon} size={18} />
      </Button>
    </Hint>
  );
}
