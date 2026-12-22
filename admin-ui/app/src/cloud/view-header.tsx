import type * as React from "react";
import { Hint } from "@/components/hint";
import { cn } from "@/lib/utils";

/** The head of one of LosOS Cloud's places, as LosOS Repos has it: the title
 *  with its hint, the buttons at the column's right edge. `lead` takes the
 *  title's place inside a folder or a person. */
export function ViewHeader({
  title,
  summary = "",
  lead = false,
  children,
}: {
  title: string;
  /** What the page is, on its title. */
  summary?: string;
  lead?: React.ReactNode;
  children?: React.ReactNode;
}) {
  return (
    <div className="flex min-h-9 flex-wrap items-center gap-3" data-view-header>
      {/* A folder's path takes a phone's whole row, over the buttons. */}
      <div className={cn("flex min-w-0", lead !== false && "max-sm:basis-full")}>
        {lead === false ? (
          <Hint text={summary}>
            <h1 className="text-[19px] leading-tight font-semibold tracking-tight">{title}</h1>
          </Hint>
        ) : (
          lead
        )}
      </div>
      <div className="ml-auto flex flex-wrap items-center gap-2 empty:hidden">{children}</div>
    </div>
  );
}
