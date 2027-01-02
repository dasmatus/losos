import * as React from "react";
import { FieldError, Input } from "@/components/ui/input";
import { heldWhy } from "./held-link";
import { Row, RowText } from "./rows";
import type { Slot } from "./site-settings";

/* A whole number of something, or nothing (null, which the placeholder
 * names). Commits on blur or Enter, as the Advanced pane's fields do. */
export function NumberRow({
  id,
  slot,
  title,
  hint,
  unit,
  empty,
  off = false,
  last,
}: {
  id: string;
  slot: Slot;
  title: string;
  hint?: string;
  unit?: string;
  /** What an empty field means: "Never", "No limit", "30 by default". */
  empty: string;
  off?: boolean;
  last?: boolean;
}) {
  const errorId = React.useId();
  const shown = slot.raw === null || slot.raw === "null" ? "" : slot.raw;
  const [text, setText] = React.useState(shown);
  // The draft moved under us (discard, a reload): follow it.
  React.useEffect(() => setText(shown), [shown]);

  const commit = () => {
    const trimmed = text.trim();
    if (trimmed === shown) return;
    // An empty field is null where the option takes one, else the default:
    // no line at all.
    if (trimmed.length === 0) slot.set(slot.option.editor.kind === "nullable" ? "null" : null);
    else slot.set(trimmed);
  };

  return (
    // With a unit the field is too wide to sit beside its title on a phone.
    <Row
      last={last}
      data-option={slot.option.name}
      className={unit === undefined ? undefined : "max-sm:flex-col max-sm:items-stretch"}
    >
      <RowText htmlFor={id} title={title} hint={hint} why={heldWhy(slot.held, slot.option.name)} />
      <div className="flex shrink-0 flex-col items-end gap-1 max-sm:items-stretch">
        <span className="flex items-center gap-2">
          <Input
            id={id}
            value={text}
            placeholder={empty}
            inputMode="numeric"
            autoComplete="off"
            disabled={slot.disabled || off}
            aria-invalid={slot.problem !== null}
            aria-describedby={slot.problem !== null ? errorId : undefined}
            className="numeric w-[7.5rem] text-right"
            onChange={(event) => setText(event.target.value)}
            onBlur={commit}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                commit();
              }
            }}
          />
          {unit !== undefined && <span className="w-9 text-[13px] text-ink">{unit}</span>}
        </span>
        <FieldError id={errorId}>{slot.problem}</FieldError>
      </div>
    </Row>
  );
}
