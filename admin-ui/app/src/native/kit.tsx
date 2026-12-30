/* What the app's first screens are made of: the setup's page (its teal, its
 * type, its salmon: src/screens/wizard) and one sentence that says it all.
 * Every platform draws the same ones. */

import * as React from "react";

import { Hint, HintMark } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import { Salmon } from "@/screens/wizard/Salmon";
import "@/screens/wizard/wizard-page.css";
import "@/screens/wizard/wizard-foot.css";
import "./first.css";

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
      {more !== undefined && (
        <span className="whitespace-nowrap">
          {"\u00a0"}
          <HintMark text={more} className="first-more" />
        </span>
      )}
    </h1>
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

/** The gap in the sentence the person fills in. */
export function NameField(props: React.ComponentProps<"input">) {
  return <input className="first-name" autoCapitalize="off" autoCorrect="off" spellCheck={false} {...props} />;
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
