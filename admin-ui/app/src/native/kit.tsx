/* What the app's first screens are made of: the setup's page (its teal, its
 * type, its salmon: src/screens/wizard) and one sentence that says it all.
 * Every platform draws the same ones. */

import * as React from "react";
import { ChevronDown } from "@keyline-icons/react";

import { Hint, HintMark } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { Salmon } from "@/screens/wizard/Salmon";
import "@/screens/wizard/wizard-page.css";
import "@/screens/wizard/wizard-foot.css";
import "./first.css";
import "./first-salmon.css";
import "./first-small.css";

/** The whole window. `bar` is the strip the window is dragged by. */
export function Stage({ bar, children }: { bar: React.ReactNode; children: React.ReactNode }) {
  return (
    <main className="wizard-page first-page">
      {bar}
      <div className="wizard-step">{children}</div>
      <div className="wizard-foot justify-end!">
        <Salmon />
      </div>
    </main>
  );
}

/** The sentence a screen is. A mark at its end holds what explains it. */
export function Say({ more, children }: { more?: React.ReactNode; children: React.ReactNode }) {
  return (
    <h1 className="first-say">
      {children}
      {more !== undefined && <More text={more} />}
    </h1>
  );
}

/** The mark that explains the sentence, on the line of the word before it. */
function More({ text }: { text: React.ReactNode }) {
  return (
    <span className="whitespace-nowrap">
      {"\u00a0"}
      <HintMark text={text} className="first-more" />
    </span>
  );
}

/** A name inside the sentence. */
export function Name({ hint, children }: { hint?: string; children: string }) {
  const chip = (
    <span className="first-name" aria-description={hint}>
      {children}
    </span>
  );
  return hint === undefined ? chip : <Hint text={hint} silent>{chip}</Hint>;
}

export interface Choice {
  value: string;
  label: string;
}

/** The device's own list, opened by pressing `children`. With no `value`
 *  it is a question, and `label` says what it asks. */
export function Pick({
  label,
  value,
  choices,
  onPick,
  className,
  disabled = false,
  children,
}: {
  label: string;
  value?: string;
  choices: Choice[];
  onPick: (value: string) => void;
  className: string;
  disabled?: boolean;
  children: React.ReactNode;
}) {
  return (
    <span className={cn("first-pick", className)}>
      <span className="first-picked" aria-hidden="true">
        {children}
      </span>
      <KeylineIcon icon={ChevronDown} size={24} strokeWidth={2.5} color="currentColor" className="first-arrow" aria-hidden="true" />
      <select aria-label={label} value={value ?? ""} disabled={disabled} onChange={(event) => onPick(event.currentTarget.value)}>
        {value === undefined && (
          <option value="" disabled hidden>
            {label}
          </option>
        )}
        {choices.map((choice) => (
          <option key={choice.value} value={choice.value}>
            {choice.label}
          </option>
        ))}
      </select>
    </span>
  );
}

/** The gap in the sentence the person fills in. */
export function NameField({ more, ...props }: React.ComponentProps<"input"> & { more?: React.ReactNode }) {
  const field = <input className={cn("first-name", more !== undefined && "max-w-[calc(100%-1.4em)]")} autoCapitalize="off" autoCorrect="off" spellCheck={false} {...props} />;
  return more === undefined ? field : <span className="whitespace-nowrap">{field}<More text={more} /></span>;
}

export function Actions({ children }: { children: React.ReactNode }) {
  return <div className="first-actions">{children}</div>;
}

export function Action({ primary = false, className, ...props }: React.ComponentProps<"button"> & { primary?: boolean }) {
  return <Button size="lg" variant={primary ? "primary" : "outline"} className={cn("first-action", className)} {...props} />;
}

export function Note({ children, tone = "plain" }: { children: React.ReactNode; tone?: "plain" | "bad" }) {
  return <p className={tone === "bad" ? "first-bad" : "wizard-lead"}>{children}</p>;
}
