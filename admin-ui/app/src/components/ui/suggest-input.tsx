import type * as React from "react";
import { Autocomplete } from "@base-ui/react/autocomplete";
import { Hint } from "@/components/hint";
import { Input } from "@/components/ui/input";
import { useLayer } from "@/components/ui/layer-context";
import { menuPanel, menuRow } from "@/components/ui/menu-look";
import { cn } from "@/lib/utils";

/* A text field that offers a few values and still takes any other. The list
 * looks like the dropdown menu and stands under the field, at its width. It
 * takes the place of <datalist>, which the browser draws in its own colours
 * and where it likes. People are offered by PeopleField
 * (contacts/suggest.tsx), which asks the box for them. */

export interface Suggested {
  value: string;
  /** What the value is for, shown as a hint on its row. */
  about?: string | undefined;
}

type SuggestInputProps = Omit<React.ComponentProps<typeof Input>, "value" | "defaultValue" | "onChange" | "list"> & {
  value: string;
  onValueChange: (value: string) => void;
  suggestions: readonly Suggested[];
};

export function SuggestInput({ value, onValueChange, suggestions, disabled = false, ...props }: SuggestInputProps) {
  return (
    <Autocomplete.Root
      items={suggestions}
      itemToStringValue={(item: Suggested) => item.value}
      value={value}
      // Base UI empties the field on Escape once the list is closed. In a
      // plain text field Escape leaves the words alone, so this does too.
      onValueChange={(next, details) => {
        if (details.reason !== "escape-key") onValueChange(next);
      }}
      openOnInputClick
      disabled={disabled}
    >
      <Autocomplete.Input
        render={<Input {...props} />}
        // Escape closes an open list and not the dialog around the field.
        onKeyDown={(event) => {
          if (event.key === "Escape" && event.currentTarget.getAttribute("aria-expanded") === "true") event.preventDefault();
        }}
      />
      <Autocomplete.Portal container={useLayer()}>
        <Autocomplete.Positioner align="start" sideOffset={4} className="isolate z-50 outline-none data-empty:hidden">
          <Autocomplete.Popup
            data-slot="suggest-input-list"
            className={cn(menuPanel, "max-h-[min(16rem,var(--available-height))] w-(--anchor-width) overflow-y-auto")}
          >
            <Autocomplete.List>
              {(item: Suggested) => (
                <Autocomplete.Item key={item.value} value={item} data-value={item.value} className={menuRow}>
                  <Suggestion {...item} />
                </Autocomplete.Item>
              )}
            </Autocomplete.List>
          </Autocomplete.Popup>
        </Autocomplete.Positioner>
      </Autocomplete.Portal>
    </Autocomplete.Root>
  );
}

function Suggestion({ value, about }: Suggested) {
  const name = <span className="min-w-0 flex-1 truncate">{value}</span>;
  return about === undefined ? name : <Hint text={about} focusable={false}>{name}</Hint>;
}
