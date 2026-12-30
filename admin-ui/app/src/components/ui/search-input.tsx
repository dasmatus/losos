import type * as React from "react";
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/components/ui/input-group";
import { KeylineIcon } from "@/lib/icon";
import { Search } from "@keyline-icons/react";

/* The one search box: a magnifier in front of a `type="search"` input.
 * `className` sizes the box; everything else goes to the input. Name it
 * with `aria-label` or a label of its own. */
export function SearchInput({ className, ...props }: Omit<React.ComponentProps<"input">, "type">) {
  return (
    <InputGroup className={className}>
      <InputGroupAddon>
        <KeylineIcon icon={Search} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </InputGroupAddon>
      <InputGroupInput type="search" {...props} />
    </InputGroup>
  );
}
