import type * as React from "react";
import { Hint } from "@/components/hint";
import { cn } from "@/lib/utils";

/* The head of a page in the LosOS Repos look: its title on the left and its
 * one main button on the right, over plain rows with no card around them. */

export function PageTitle({ children, className }: { children: React.ReactNode; className?: string }) {
  return <h1 className={cn("text-[19px] leading-tight font-semibold tracking-tight", className)}>{children}</h1>;
}

export function PageHeader({
  title,
  hint,
  children,
}: {
  title: React.ReactNode;
  /** What the page is for, as a tooltip on its title. */
  hint?: React.ReactNode;
  /** The page's main button, and whatever little goes beside it. */
  children?: React.ReactNode;
}) {
  return (
    <header className="flex min-h-9 flex-wrap items-center gap-3">
      {hint === undefined ? (
        <PageTitle>{title}</PageTitle>
      ) : (
        <Hint text={hint}>
          <h1 className="text-[19px] leading-tight font-semibold tracking-tight">{title}</h1>
        </Hint>
      )}
      {children !== undefined && <div className="ml-auto flex items-center gap-2">{children}</div>}
    </header>
  );
}

/** A part of a page: a title that stays readable over the background, and
 *  its own small button. */
export function PageSection({
  title,
  hint,
  action,
  children,
  ...props
}: {
  title: string;
  hint?: React.ReactNode;
  action?: React.ReactNode;
} & Omit<React.ComponentPropsWithoutRef<"section">, "title">) {
  const heading = <h2 className="text-[15px] leading-snug font-semibold text-ink">{title}</h2>;
  return (
    <section className="flex flex-col gap-2" {...props}>
      <div className="flex min-h-8 items-center justify-between gap-3">
        {hint === undefined ? heading : <Hint text={hint}>{heading}</Hint>}
        {action}
      </div>
      {children}
    </section>
  );
}
