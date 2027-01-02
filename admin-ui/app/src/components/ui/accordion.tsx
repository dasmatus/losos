import * as React from "react";
import { Accordion as AccordionPrimitive } from "@base-ui/react/accordion";
import { Hint, type HintControl } from "@/components/hint";
import { cn } from "@/lib/utils";
import { KeylineIcon } from "@/lib/icon";
import { ArrowDown } from "@keyline-icons/react";
import { FoldsContext } from "./folds-context";

/* shadcn/ui's Accordion from its base registry, on Base UI, for the same
 * reason as collapsible.tsx: the panel's measured height arrives as
 * --accordion-panel-height through CSSOM, which the admin CSP allows, and
 * nothing injects a <style> element, which it refuses.
 *
 * Laid out for a settings pane rather than as shadcn's bordered list: each
 * trigger is a card the width of the pane (the look of a `Group` holding one
 * row), and its panel holds ordinary sections under it. The panel stays
 * mounted while closed, `hidden`, so a folded section keeps its draft and
 * is out of the tab order. */

function Accordion({ className, children, ...props }: AccordionPrimitive.Root.Props) {
  // The settings sections inside stay flat: no fold inside a fold.
  return (
    <FoldsContext.Provider value={null}>
      <AccordionPrimitive.Root
        data-slot="accordion"
        multiple
        className={cn("mb-6 flex flex-col gap-3 last:mb-0", className)}
        {...props}
      >
        {children}
      </AccordionPrimitive.Root>
    </FoldsContext.Provider>
  );
}

function AccordionItem({ className, ...props }: AccordionPrimitive.Item.Props) {
  return <AccordionPrimitive.Item data-slot="accordion-item" className={cn("flex flex-col", className)} {...props} />;
}

interface AccordionTriggerProps extends AccordionPrimitive.Trigger.Props {
  /** What is inside, at a glance: a tooltip on the title. */
  detail?: React.ReactNode;
  /** `card`: a card the width of the pane. `heading`: a settings group's
   *  small title (rows.tsx GroupTitle) over the card it folds. */
  variant?: "card" | "heading";
}

enum TriggerLook {
  Card = "rounded-card border border-line bg-surface px-3.5 py-3 text-ink shadow-card hover:bg-sunk/60",
  Heading = "rounded-control px-1.5 py-1 text-ink hover:bg-sunk/60",
}

enum TitleLook {
  Card = "block text-sm leading-snug font-medium text-ink",
  Heading = "block text-[12.5px] leading-snug font-medium",
}

function AccordionTrigger({ className, children, detail, variant = "card", onFocus, onBlur, onKeyDown, ...props }: AccordionTriggerProps) {
  const heading = variant === "heading";
  const title = heading ? TitleLook.Heading : TitleLook.Card;
  const hintId = React.useId();
  const hint = React.useRef<HintControl>(null);
  const hasDetail = detail !== undefined && detail !== null;
  return (
    <>
      {/* The explanation's words for a screen reader, outside the button so
          they are not part of its name. */}
      {hasDetail && (
        <span id={hintId} data-slot="hint" className="sr-only">
          {detail}
        </span>
      )}
      {/* A settings group's title stays the h2 it was as a GroupTitle. */}
      <AccordionPrimitive.Header className="m-0" render={heading ? <h2 /> : undefined}>
        <AccordionPrimitive.Trigger
          data-slot="accordion-trigger"
          aria-describedby={hasDetail ? hintId : undefined}
          // The explanation opens under the title on keyboard focus too.
          onFocus={(event) => {
            onFocus?.(event);
            if (hasDetail && event.currentTarget.matches(":focus-visible")) hint.current?.showUnder(event.currentTarget);
          }}
          onBlur={(event) => {
            onBlur?.(event);
            hint.current?.close();
          }}
          onKeyDown={(event) => {
            onKeyDown?.(event);
            if (event.key === "Escape") hint.current?.close();
          }}
          className={cn(
            "group/accordion flex w-full items-center justify-between gap-4 text-left",
            heading ? TriggerLook.Heading : TriggerLook.Card,
            "transition-colors duration-150",
            "outline-none focus-visible:ring-2 focus-visible:ring-accent/40",
            className,
          )}
          {...props}
        >
          <span className="min-w-0 flex-1">
            {hasDetail ? (
              <Hint text={detail} focusable={false} silent control={hint}>
                <span data-slot="accordion-title" className={title}>{children}</span>
              </Hint>
            ) : (
              <span data-slot="accordion-title" className={title}>{children}</span>
            )}
          </span>
          <KeylineIcon
            icon={ArrowDown}
            size={heading ? 14 : 16}
            strokeWidth={1.5}
            color="currentColor"
            aria-hidden="true"
            className="shrink-0 text-faint transition-transform duration-200 group-data-[panel-open]/accordion:rotate-180"
          />
        </AccordionPrimitive.Trigger>
      </AccordionPrimitive.Header>
    </>
  );
}

function AccordionContent({ className, keepMounted = true, children, ...props }: AccordionPrimitive.Panel.Props) {
  return (
    <AccordionPrimitive.Panel
      data-slot="accordion-content"
      keepMounted={keepMounted}
      className={cn(
        "h-(--accordion-panel-height) overflow-hidden transition-[height] duration-200 ease-out",
        "data-starting-style:h-0 data-ending-style:h-0 data-still:transition-none",
        // A picker's open list may reach past the end of its section.
        "has-[[role=listbox]:not([hidden])]:overflow-visible",
      )}
      {...props}
    >
      <div className={cn("pt-4 pb-2", className)}>{children}</div>
    </AccordionPrimitive.Panel>
  );
}

export { Accordion, AccordionItem, AccordionTrigger, AccordionContent };
