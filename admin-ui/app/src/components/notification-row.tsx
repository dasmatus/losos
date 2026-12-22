import { Menu } from "@base-ui/react/menu";
import { RotateCcw, X } from "@keyline-icons/react";

import { useActionLink } from "@/components/notification-actions";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import {
  dismissNotification,
  markNotificationRead,
  restoreNotification,
  type NotificationEntry,
} from "@/lib/notification-center";
import { cn } from "@/lib/utils";

/** One event under the bell: what it said, what can be done about it (icons),
 *  and the button that dismisses or restores it. */
export function Row({
  entry,
  clock,
}: {
  entry: NotificationEntry;
  clock: Intl.DateTimeFormat;
}) {
  const t = useT();
  const link = useActionLink();
  const unread = !entry.dismissed && !entry.read;
  return (
    <div
      data-notification-entry={entry.id}
      data-dismissed={entry.dismissed || undefined}
      data-unread={unread || undefined}
      className="group/row flex items-start gap-0.5 rounded-control hover:bg-surface"
    >
      <Menu.Item closeOnClick={false} onClick={() => markNotificationRead(entry.id)} className="flex min-w-0 flex-1 items-start gap-2 rounded-control px-2 py-2 text-left outline-none select-none data-highlighted:bg-surface">
        <span className="mt-1.5 flex size-2 shrink-0 items-center justify-center">
          {unread && <span className="size-2 rounded-full bg-accent" aria-hidden="true" />}
        </span>
        <span className="min-w-0 flex-1">
          <span className="flex flex-wrap items-baseline gap-x-2">
            <span className={cn("truncate text-[12.5px] leading-tight", unread ? "font-medium text-ink" : "text-muted")}>
              {entry.title}
            </span>
            <span className="shrink-0 text-[10.5px] tabular-nums text-faint">{clock.format(entry.at)}</span>
          </span>
          {entry.description !== undefined && (
            <span className="mt-0.5 line-clamp-2 text-[11.5px] leading-snug text-ink" data-private={entry.source === "person" ? "" : undefined}>{entry.description}</span>
          )}
          <span className="mt-1 flex flex-wrap items-center gap-1.5 text-[10.5px] text-faint">
            <span>{t(`notifications.source.${entry.source}`)}</span>
            {entry.dismissed && <span data-notification-state="dismissed">{t("notifications.state.dismissed")}</span>}
            {entry.queued && <span data-notification-state="queued">{t("notifications.state.queued")}</span>}
          </span>
        </span>
      </Menu.Item>
      {(entry.actions ?? []).map((action) => (
        <Menu.LinkItem
          key={`${action.kind} ${action.href}`}
          closeOnClick
          onClick={() => markNotificationRead(entry.id)}
          render={link({ action, className: "mt-1.5 size-7 data-highlighted:bg-sunk" })}
        />
      ))}
      <Menu.Item
        closeOnClick={false}
        onClick={() => (entry.dismissed ? restoreNotification(entry.id) : dismissNotification(entry.id))}
        aria-label={entry.dismissed ? t("notifications.restoreLabel", { title: entry.title }) : t("notifications.dismiss")}
        title={entry.dismissed ? t("notifications.restore") : t("notifications.dismiss")}
        data-row-action={entry.dismissed ? "restore" : "dismiss"}
        className="mt-1.5 flex size-7 shrink-0 items-center justify-center rounded-control text-faint outline-none select-none hover:bg-sunk hover:text-ink data-highlighted:bg-sunk data-highlighted:text-ink"
      >
        <KeylineIcon
          icon={entry.dismissed ? RotateCcw : X}
          size={14}
          strokeWidth={1.5}
          color="currentColor"
          aria-hidden="true"
        />
      </Menu.Item>
    </div>
  );
}
