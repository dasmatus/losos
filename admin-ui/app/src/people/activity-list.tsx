import * as React from "react";
import { Skeleton } from "@/components/ui/skeleton";
import { ago, type Loaded } from "@/home/load";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useLocale } from "@/lib/i18n-react";

/* One app's part of the card a person's name opens: its name, and the
 * newest things the reader shares with that person there. An app this box
 * does not run, or one with nothing to show, draws nothing. */

/** How many lines each app gets. */
const shown = 3;

/** One line: where it leads, and when it was. */
export interface Happening {
  key: string;
  href: string;
  title: string;
  /** Already masked where it is somebody's words. */
  detail?: React.ReactNode;
  /** In milliseconds; null when nothing says. */
  at: number | null;
}

function Line({ item }: { item: Happening }) {
  const locale = useLocale();
  return (
    <li>
      <a
        href={item.href}
        data-testid="person-card-item"
        className="block rounded-control px-2 py-1.5 text-ink no-underline transition-colors duration-150 hover:bg-sunk focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none"
      >
        <span className="flex items-baseline gap-2">
          <span className="min-w-0 flex-1 truncate text-[13px]">{item.title}</span>
          {item.at !== null && <span className="shrink-0 text-[11.5px] text-muted">{ago(item.at, locale)}</span>}
        </span>
        {item.detail !== undefined && <span className="block truncate text-[12px] text-muted">{item.detail}</span>}
      </a>
    </li>
  );
}

export function ActivityList({
  id,
  icon,
  title,
  items,
}: {
  id: "chat" | "mail" | "forum";
  icon: IconComponent;
  title: string;
  items: Loaded<Happening[]>;
}) {
  const heading = React.useId();
  if (items.state === "absent" || (items.state === "ready" && items.value.length === 0)) return null;
  return (
    <section aria-labelledby={heading} data-testid={`person-card-${id}`}>
      <h3 id={heading} className="flex items-center gap-1.5 px-2 pb-0.5 text-[12px] font-medium text-muted">
        <KeylineIcon icon={icon} size={13} aria-hidden="true" />
        {title}
      </h3>
      {items.state === "loading" ? (
        <Skeleton className="mx-2 my-1.5 h-4 w-2/3" />
      ) : (
        <ul>
          {items.value.slice(0, shown).map((item) => (
            <Line key={item.key} item={item} />
          ))}
        </ul>
      )}
    </section>
  );
}
