/* What every step of the setup is made of: its title and sentence, the
 * label over a value to read, and the row of buttons that ends it. */

import type * as React from "react";
import { cn } from "@/lib/utils";

/** A step's own title and the sentence under it. */
export function StepHead({ title, children }: { title: string; children?: React.ReactNode }) {
  return (
    <header>
      <h1 className="wizard-title">{title}</h1>
      {children !== undefined && <p className="wizard-lead">{children}</p>}
    </header>
  );
}

/** The step's buttons: Back at the start, the way on at the end. */
export function StepActions({ children }: { children: React.ReactNode }) {
  return <div className="wizard-actions flex flex-wrap items-center gap-2.5">{children}</div>;
}

/** What each step gets from the wizard to put in its row of buttons. */
export interface StepNav {
  /** The Back button, or null on the first step. */
  back: React.ReactNode;
  /** The button to the next step. */
  forward: React.ReactNode;
}

/** A label above a value that the owner is meant to read character by
 *  character: a fingerprint, an account name, an address. */
export function ReadoutRow({
  label,
  children,
  className,
  ...props
}: React.ComponentPropsWithoutRef<"div"> & { label: string }) {
  return (
    <div className={cn("flex flex-col gap-1", className)} {...props}>
      <span className="text-[15px] font-semibold text-ink">{label}</span>
      {children}
    </div>
  );
}

/** The body copy of a step: one or two sentences, never a wall. */
export function StepText({ className, ...props }: React.ComponentPropsWithoutRef<"p">) {
  return <p className={cn("text-[16px] leading-relaxed text-ink", className)} {...props} />;
}

/** Seven cells that light up one after another while the page waits. */
export function WaitCells() {
  return (
    <span aria-hidden="true" className="wizard-wait">
      {["a", "b", "c", "d", "e", "f", "g"].map((cell) => (
        <i key={cell} />
      ))}
    </span>
  );
}
