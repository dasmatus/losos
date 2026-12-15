import * as React from "react";
import { Card } from "@/components/ui/card";
import { Hint } from "@/components/hint";
import { openInNewTab, usePinItems } from "@/components/pin-menu";
import { Skeleton } from "@/components/ui/skeleton";
import { contextMenu } from "@/lib/context-menu";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import type { Pin } from "@/lib/pins";
import { useT } from "@/lib/i18n-react";
import { ArrowRight } from "@keyline-icons/react";

/* One card of the Overview's desk: an icon and a title, a link to the
 * app the card comes from, and the list. What the card is for is a
 * tooltip on its title, never a grey sentence under it. */
export function DeskCard({
  id,
  icon,
  title,
  about,
  more,
  children,
}: {
  id: string;
  icon: IconComponent;
  title: string;
  about: string;
  /** Where "See all" goes. */
  more?: string;
  children: React.ReactNode;
}) {
  const t = useT();
  return (
    <Card data-desk={id} className="flex min-w-0 flex-col overflow-hidden" aria-labelledby={`desk-${id}`}>
      <div className="flex items-center gap-2.5 px-5 pt-4 pb-2">
        <span className="flex size-7 shrink-0 items-center justify-center rounded-control bg-accent-wash text-accent">
          <KeylineIcon icon={icon} size={16} aria-hidden="true" />
        </span>
        <Hint text={about}>
          <h2 id={`desk-${id}`} className="min-w-0 flex-1 truncate text-[15px] leading-tight font-semibold text-ink">
            {title}
          </h2>
        </Hint>
        {more !== undefined && (
          <a
            href={more}
            className="ml-auto inline-flex shrink-0 items-center gap-1 rounded-control px-1.5 py-1 text-[12.5px] font-medium text-accent no-underline hover:bg-accent-wash"
          >
            {t("home.desk.seeAll")}
            <KeylineIcon icon={ArrowRight} size={14} aria-hidden="true" />
          </a>
        )}
      </div>
      <div className="flex min-h-0 flex-1 flex-col px-2 pb-3">{children}</div>
    </Card>
  );
}

/** Three grey bars while a card reads. */
export function DeskLoading() {
  return (
    <div className="flex flex-col gap-2 px-3 py-2" aria-busy="true">
      <Skeleton className="h-4 w-3/4" />
      <Skeleton className="h-4 w-2/3" />
      <Skeleton className="h-4 w-1/2" />
    </div>
  );
}

/** A card with nothing in it: one line, and the way to make something. */
export function DeskEmpty({ text, action, href }: { text: string; action?: string; href?: string }) {
  return (
    <div className="flex flex-1 flex-col items-start gap-2 px-3 py-2 text-[13px] text-ink">
      <p>{text}</p>
      {action !== undefined && href !== undefined && (
        <a href={href} className="text-[13px] font-medium text-accent underline-offset-4 hover:underline">
          {action}
        </a>
      )}
    </div>
  );
}

/** One row of a card: a leading mark, a title, and what is beside it. */
export function DeskRow({
  href,
  mark,
  title,
  side,
  pin,
  name,
}: {
  href: string;
  mark: React.ReactNode;
  title: React.ReactNode;
  side?: React.ReactNode;
  /** What its right-click menu pins to the sidebar, under `name`. */
  pin: Pin;
  name: string;
}) {
  const items = usePinItems();
  return (
    <li>
      <a
        href={href}
        ref={contextMenu(() => ({ label: name, sections: [[items.newTab(() => openInNewTab(href))], [items.pin(pin, pin.kind === "issue" ? name : undefined)]] }))}
        className="flex min-w-0 items-center gap-3 rounded-control px-3 py-2 text-ink no-underline transition-colors duration-150 hover:bg-sunk focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none"
      >
        <span className="flex size-5 shrink-0 items-center justify-center text-muted">{mark}</span>
        <span className="min-w-0 flex-1 truncate text-[13.5px]">{title}</span>
        {side !== undefined && <span className="numeric shrink-0 text-[12px] text-muted">{side}</span>}
      </a>
    </li>
  );
}
