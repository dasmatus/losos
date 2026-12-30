import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { ACCENTS, type Accent } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { Check } from "@keyline-icons/react";

/* The six colours a person or a calendar can have, one of them picked. */
export function AccentPicker({
  value,
  onChange,
  nameOf,
  disabled,
  className,
  testId,
  ...label
}: {
  /** `null` when the colour is none of them. */
  value: Accent | null;
  onChange: (accent: Accent) => void;
  nameOf: (accent: Accent) => string;
  disabled?: boolean;
  className?: string;
  /** On every colour, for the tests. */
  testId?: string;
  "aria-label"?: string;
  "aria-labelledby"?: string;
}) {
  return (
    <ToggleGroup
      value={value ?? ""}
      onValueChange={(next) => onChange(next as Accent)}
      className={cn("flex-wrap gap-2 border-0 bg-transparent", className)}
      {...label}
    >
      {ACCENTS.map((accent) => (
        <ToggleGroupItem
          key={accent}
          value={accent}
          size="icon"
          data-accent={accent}
          data-testid={testId}
          aria-label={nameOf(accent)}
          title={nameOf(accent)}
          disabled={disabled}
          className={cn(
            "rounded-full bg-person text-surface ring-offset-2 ring-offset-surface hover:text-surface",
            "data-[state=on]:bg-person data-[state=on]:text-surface data-[state=on]:shadow-none",
            "focus-visible:ring-accent",
            value === accent ? "ring-2 ring-person" : "hover:ring-2 hover:ring-line",
          )}
        >
          {value === accent && <KeylineIcon icon={Check} size={14} strokeWidth={2} color="currentColor" aria-hidden="true" />}
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}
