import { Hint } from "@/components/hint";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { CalendarEvent } from "@/lib/api";
import { Video } from "@keyline-icons/react";

/** The mark in front of an event that is a video call. */
function CallMark({ event }: { event: CalendarEvent }) {
  if (event.call === undefined || event.call === "") return null;
  return <KeylineIcon icon={Video} size={12} strokeWidth={1.75} className="mr-1 inline shrink-0 align-[-2px] text-person" aria-hidden="true" />;
}

/** What an event is called; its tooltip has the whole name and the place. */
export function EventName({ event, className }: { event: CalendarEvent; className?: string }) {
  const t = useT();
  const name = event.summary || t("calendar.untitled");
  return (
    <Hint text={[name, event.location].filter(Boolean).join(" · ")} focusable={false}>
      <span className={cn("block truncate", className)}>
        <CallMark event={event} />
        {name}
      </span>
    </Hint>
  );
}
