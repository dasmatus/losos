/* One field of the strip under the bar (fields.tsx): a text, date or
 * code box, a checkbox, or a list of choices, with its label. */

import * as React from "react";
import { CodeLineSoon } from "@/components/code-line-soon";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Checkbox } from "@/components/ui/checkbox";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { texHelp } from "@/lib/formula-help/language";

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
        <Checkbox id={id} checked={value === true} onChange={(e) => onChange(e.target.checked)} data-field={field.name} />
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
  if (field.kind === "code") {
    return (
      <span className="relative flex min-w-64 flex-1 items-center gap-1.5 focus-within:z-10">
        <span className="text-muted">{t(field.label)}</span>
        <CodeLineSoon className="h-8 flex-1 font-code" helper={texHelp} label={t(field.label)} field={field.name} value={typeof value === "string" ? value : ""} onChange={onChange} />
      </span>
    );
  }
  return (
    <span className="flex items-center gap-1.5">
      {label}
      <Input
        id={id}
        type={field.kind === "date" ? "date" : "text"}
        className="h-8 w-48"
        value={typeof value === "string" ? value : ""}
        data-field={field.name}
        onChange={(e) => onChange(e.target.value)}
      />
    </span>
  );
}
