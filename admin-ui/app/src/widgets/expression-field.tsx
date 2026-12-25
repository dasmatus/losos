/* One expression of a widget made from a reading, with its label. */

import * as React from "react";
import { CodeLine } from "@/components/code-line";
import { Label, LabelHint } from "@/components/ui/label";
import { useLocale } from "@/lib/i18n-react";
import { captionHelp, expressionHelp } from "./expression-help";

export interface ExpressionFieldProps {
  label: string;
  hint?: string;
  value: string;
  onChange: (value: string) => void;
  /** The reading `m` is. */
  reading: string;
  /** The list each `it` is one of. */
  items?: string;
  /** Words, with an expression only in braces. */
  caption?: boolean;
}

export function ExpressionField({ label, hint, value, onChange, reading, items, caption = false }: ExpressionFieldProps) {
  // The reader answers in the language of the page, so a new one asks again.
  const locale = useLocale();
  const helper = React.useMemo(
    () => (caption ? captionHelp(reading) : expressionHelp(reading, items)),
    [caption, items, reading, locale],
  );
  const box = React.useRef<HTMLDivElement>(null);
  return (
    <div ref={box} className="flex flex-col gap-1.5">
      <Label onClick={() => box.current?.querySelector<HTMLElement>("[data-code-line]")?.focus()}>{label}</Label>
      <CodeLine
        helper={helper}
        label={label}
        value={value}
        onChange={onChange}
        {...(caption && { className: "text-sm [--code-line-font:var(--font-ui)]" })}
      />
      {hint !== undefined && <LabelHint className="font-normal">{hint}</LabelHint>}
    </div>
  );
}
