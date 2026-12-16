/* The pieces the properties panel is built from: a titled section, a small
 * number field that commits on Enter or when it loses focus, and a row of
 * segmented choices. */

import * as React from "react";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { Hint } from "@/components/hint";
import { cn } from "@/lib/utils";

export function Section({ title, children, testId }: { title: string; children: React.ReactNode; testId?: string }) {
  return (
    <section className="border-b border-line px-3 py-3 last:border-b-0" data-testid={testId}>
      <h3 className="mb-2 text-[12px] font-semibold text-ink">{title}</h3>
      <div className="flex flex-col gap-2">{children}</div>
    </section>
  );
}

export function NumberField({ label, value, onCommit }: { label: string; value: number; onCommit: (v: number) => void }) {
  const [text, setText] = React.useState(String(Math.round(value)));
  React.useEffect(() => setText(String(Math.round(value))), [value]);
  const commit = () => {
    const v = Number(text);
    if (Number.isFinite(v) && Math.round(v) !== Math.round(value)) onCommit(Math.round(v));
    else setText(String(Math.round(value)));
  };
  return (
    <label className="flex h-7 min-w-0 items-center gap-1.5 rounded-md border border-line bg-surface px-2 text-[12px] focus-within:border-accent">
      <span className="w-3 shrink-0 font-medium text-ink">{label}</span>
      <input
        className="w-full min-w-0 bg-transparent text-ink tabular-nums outline-none"
        inputMode="numeric"
        value={text}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === "Enter") (e.target as HTMLInputElement).blur();
          if (e.key === "Escape") setText(String(Math.round(value)));
        }}
      />
    </label>
  );
}

export interface Choice {
  value: string;
  label: string;
  icon?: IconComponent;
}

/** One of a few, as pressed buttons; with icons, the words are the tooltip. */
export function Segmented({ label, value, choices, onChange }: { label: string; value: string; choices: Choice[]; onChange: (v: string) => void }) {
  return (
    <div role="radiogroup" aria-label={label} className="flex rounded-md border border-line bg-sunk p-0.5">
      {choices.map((c) => {
        const button = (
          <button
            key={c.value}
            type="button"
            role="radio"
            aria-checked={value === c.value}
            aria-label={c.label}
            className={cn(
              "flex h-6 min-w-0 flex-1 items-center justify-center rounded-[5px] px-1.5 text-[12px] text-ink",
              value === c.value && "bg-surface shadow-sm",
            )}
            onClick={() => onChange(c.value)}
          >
            {c.icon ? <KeylineIcon icon={c.icon} size={15} /> : <span className="truncate">{c.label}</span>}
          </button>
        );
        return c.icon ? (
          <Hint key={c.value} text={c.label} silent>
            {button}
          </Hint>
        ) : (
          button
        );
      })}
    </div>
  );
}

/** A small titled row: words on the left, a control on the right. */
export function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="grid grid-cols-[5.5rem_minmax(0,1fr)] items-center gap-2 text-[12px] text-ink">
      <span>{label}</span>
      {children}
    </div>
  );
}
