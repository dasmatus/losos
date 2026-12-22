import { Skeleton } from "@/components/ui/skeleton";
import { ago, type Loaded } from "@/home/load";
import type { IconComponent } from "@/lib/icon";
import { useLocale, useT } from "@/lib/i18n-react";
import { ShowcaseCard, type Arranging } from "./showcase";

/** How many lines a list on the page gets. */
const shown = 6;

export interface MadeLine {
  key: string;
  href: string;
  title: string;
  detail: string;
  /** In milliseconds. */
  at: number;
}

/** The parts the box fills in by itself: what someone wrote in LosOS Forum,
 *  and the repositories of theirs the reader may open. */
export function Made({
  id,
  icon,
  title,
  lines,
  arranging,
}: {
  id: "forum" | "repos";
  icon: IconComponent;
  title: string;
  lines: Loaded<MadeLine[]>;
  arranging: Arranging | undefined;
}) {
  const t = useT();
  const locale = useLocale();
  const none = lines.state === "absent" || (lines.state === "ready" && lines.value.length === 0);
  if (none && arranging === undefined) return null;
  return (
    <ShowcaseCard id={id} icon={icon} title={title} arranging={arranging}>
      {none ? (
        <p className="px-4 py-5 text-[13px] text-ink">{t(`profile.page.${id}.none`)}</p>
      ) : lines.state !== "ready" ? (
        <Skeleton className="mx-4 my-5 h-4 w-2/3" />
      ) : (
        <ul className="p-2">
          {lines.value.slice(0, shown).map((line) => (
            <li key={line.key}>
              <a
                href={line.href}
                className="block rounded-control px-2 py-2 text-ink no-underline transition-colors duration-150 hover:bg-sunk focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none"
              >
                <span className="flex items-baseline gap-2">
                  <span className="min-w-0 flex-1 truncate text-[14px]">{line.title}</span>
                  <span className="shrink-0 text-[12px] text-muted">{ago(line.at, locale)}</span>
                </span>
                {line.detail !== "" && <span className="block truncate text-[13px] text-muted">{line.detail}</span>}
              </a>
            </li>
          ))}
        </ul>
      )}
    </ShowcaseCard>
  );
}
