import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { nixString } from "@/lib/api";
import { nixUnquote } from "@/lib/option-value";
import { heldWhy } from "./held-link";
import { Row, RowText } from "./rows";
import type { Slot } from "./site-settings";

/* A choice from a fixed list. `nullable`: the first choice, "", is null. */
export function SelectRow({
  id,
  slot,
  title,
  hint,
  choices,
  nullable = false,
  last,
}: {
  id: string;
  slot: Slot;
  title: string;
  hint?: string;
  choices: readonly (readonly [string, string])[];
  nullable?: boolean;
  last?: boolean;
}) {
  const value = slot.raw === null || slot.raw === "null" ? "" : (nixUnquote(slot.raw) ?? "");
  return (
    <Row last={last} data-option={slot.option.name} className="max-sm:flex-col max-sm:items-stretch">
      <RowText htmlFor={id} title={title} hint={hint} why={heldWhy(slot.held, slot.option.name)} />
      <NativeSelect
        id={id}
        value={value}
        disabled={slot.disabled}
        aria-invalid={slot.problem !== null}
        onChange={(event) => {
          const next = event.target.value;
          slot.set(nullable && next === "" ? "null" : nixString(next));
        }}
      >
        {choices.map(([choice, label]) => (
          <NativeSelectOption key={choice} value={choice}>
            {label}
          </NativeSelectOption>
        ))}
      </NativeSelect>
    </Row>
  );
}
