import type * as React from "react";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { ArrowRight } from "@keyline-icons/react";

export interface DisclosureProps extends Omit<React.ComponentPropsWithoutRef<"div">, "title"> {
  /** The words that open it. */
  title: React.ReactNode;
  defaultOpen?: boolean;
  triggerClassName?: string;
}

/* Something more, one press away, inside a card or a dialog: a chevron, a
 * line of words, and what they fold. A settings pane folds whole sections
 * with Accordion instead. */
export function Disclosure({ title, defaultOpen = false, className, triggerClassName, children, ...props }: DisclosureProps) {
  return (
    <Collapsible defaultOpen={defaultOpen} data-slot="disclosure" className={className} {...props}>
      <CollapsibleTrigger
        className={cn(
          "group/disclosure flex w-fit items-center gap-1.5 rounded-control text-left text-[13px] font-medium text-ink",
          "outline-none focus-visible:ring-2 focus-visible:ring-accent/40",
          triggerClassName,
        )}
      >
        <KeylineIcon
          icon={ArrowRight}
          size={14}
          strokeWidth={1.5}
          color="currentColor"
          className="shrink-0 text-faint transition-transform duration-150 group-data-panel-open/disclosure:rotate-90"
          aria-hidden="true"
        />
        {title}
      </CollapsibleTrigger>
      <CollapsibleContent>{children}</CollapsibleContent>
    </Collapsible>
  );
}
