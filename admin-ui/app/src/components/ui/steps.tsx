import type { ReactNode } from "react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { Check } from "@keyline-icons/react";

/* A task in numbered steps: the finished ones carry a check, the one to do
 * now is tinted and holds its button, and the later ones say what opens
 * them. */

export type StepState = "done" | "now" | "later";

export function Steps({ label, children }: { label: string; children: ReactNode }) {
  return (
    <ol aria-label={label} className="m-0 list-none overflow-hidden rounded-card border border-line bg-surface p-0">
      {children}
    </ol>
  );
}

const marks: Record<StepState, string> = {
  done: "bg-ok text-surface",
  now: "bg-accent text-surface",
  later: "border border-glyph text-ink",
};

export interface StepProps {
  number: number;
  state: StepState;
  /** The state in words, for a screen reader. */
  said: string;
  title: string;
  text?: ReactNode;
  /** What to press. */
  children?: ReactNode;
  name: string;
}

export function Step({ number, state, said, title, text, children, name }: StepProps) {
  return (
    <li
      aria-current={state === "now" ? "step" : undefined}
      data-step={name}
      data-step-state={state}
      className={cn("flex gap-4 border-b border-hair px-5 py-4 last:border-b-0 max-sm:gap-3 max-sm:px-3.5", state === "now" && "bg-accent-wash")}
    >
      <span
        aria-hidden="true"
        className={cn("numeric flex size-7 shrink-0 items-center justify-center rounded-full text-sm font-semibold", marks[state])}
      >
        {state === "done" ? <KeylineIcon icon={Check} size={17} strokeWidth={2.5} /> : number}
      </span>
      <div className="flex min-w-0 flex-1 flex-col items-start gap-1 pt-0.5">
        <p className="text-[15px] leading-snug font-semibold text-ink">
          {title}
          <span className="sr-only">, {said}</span>
        </p>
        {text !== undefined && <p className="text-sm leading-relaxed text-ink">{text}</p>}
        {children !== undefined && children !== null && children !== false && <div className="flex flex-wrap items-center gap-2.5 pt-2">{children}</div>}
      </div>
    </li>
  );
}
