/* One field of the strip under the bar (fields.tsx): a text, date or
 * code box, a checkbox, or a list of choices, with its label. */

import * as React from "react";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";

export type Field =
  | { name: string; label: MessageKey; kind: "text" | "date" | "code" }
  | { name: string; label: MessageKey; kind: "flag" }
  | { name: string; label: MessageKey; kind: "choice"; choices: readonly string[]; words?: (v: string) => MessageKey; optional?: boolean };

export function FieldInput({ field, value, onChange }: { field: Field; value: unknown; onChange: (v: unknown) => void }) {
  const t = useT();
  const id = React.useId();
  const label = (
    <label htmlFor={id} className="text-muted">
      {t(field.label)}
    </label>
  );
  if (field.kind === "flag") {
    return (
      <span className="flex items-center gap-1.5">
        <input id={id} type="checkbox" checked={value === true} onChange={(e) => onChange(e.target.checked)} data-field={field.name} />
        {label}
      </span>
    );
  }
  if (field.kind === "choice") {
    return (
      <span className="flex items-center gap-1.5">
        {label}
        <NativeSelect
          id={id}
          className="w-36 [&_select]:h-8"
          value={typeof value === "string" ? value : ""}
          data-field={field.name}
          onChange={(e) => onChange(e.target.value === "" ? null : e.target.value)}
        >
          {field.optional && <NativeSelectOption value="">—</NativeSelectOption>}
          {field.choices.map((c) => (
            <NativeSelectOption key={c} value={c}>
              {field.words ? t(field.words(c)) : c}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      </span>
    );
  }
  return (
    <span className={field.kind === "code" ? "flex min-w-64 flex-1 items-center gap-1.5" : "flex items-center gap-1.5"}>
      {label}
      <Input
        id={id}
        type={field.kind === "date" ? "date" : "text"}
        className={field.kind === "code" ? "h-8 flex-1 font-code" : "h-8 w-48"}
        value={typeof value === "string" ? value : ""}
        spellCheck={field.kind !== "code"}
        data-field={field.name}
        onChange={(e) => onChange(e.target.value)}
      />
    </span>
  );
}
