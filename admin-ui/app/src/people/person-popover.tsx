import * as React from "react";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { SharedRoom } from "./activity";
import { PersonCard } from "./person-card";
import type { Who } from "./who";

/** A page inside a modal dialog is all a press can reach, so the card is
 *  drawn there; anywhere else it goes on the page itself. */
const dialogOf = (node: Element | null): HTMLElement | undefined =>
  node?.closest<HTMLElement>("dialog[open]") ?? undefined;

/** Makes a person's name or picture open their card. `picture` is for the
 *  one of a pair the keyboard skips, since the name beside it does the same. */
export function PersonPopover({
  who,
  rooms,
  picture = false,
  label = false,
  className,
  children,
}: {
  who: Who;
  /** The rooms a page knows of by itself (LosOS Chat). */
  rooms?: () => SharedRoom[];
  picture?: boolean;
  /** Says whose card it opens, where only a picture is drawn. */
  label?: boolean;
  className?: string;
  children: React.ReactNode;
}) {
  const t = useT();
  const trigger = React.useRef<HTMLButtonElement>(null);
  const [open, setOpen] = React.useState(false);
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        ref={trigger}
        tabIndex={picture ? -1 : undefined}
        aria-label={picture || label ? t("profile.card.open", { name: who.displayName }) : undefined}
        data-testid={picture ? "person-picture" : "person-name"}
        className={cn(
          "min-w-0 cursor-pointer text-left focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none",
          picture ? "rounded-full" : "rounded-control hover:underline",
          className,
        )}
        onClick={(event) => event.stopPropagation()}
      >
        {children}
      </PopoverTrigger>
      <PopoverContent
        side="bottom"
        container={dialogOf(trigger.current)}
        aria-label={t("profile.card.open", { name: who.displayName })}
        data-testid="person-card"
        className="max-h-[min(34rem,var(--available-height))] w-80 max-w-[calc(100vw-1rem)] overflow-x-hidden overflow-y-auto"
        onClick={(event) => event.stopPropagation()}
      >
        {open && <PersonCard who={who} live={rooms?.() ?? []} />}
      </PopoverContent>
    </Popover>
  );
}
