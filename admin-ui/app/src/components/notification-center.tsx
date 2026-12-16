import * as React from "react";
import { Menu } from "@base-ui/react/menu";
import { KeylineIcon } from "@/lib/icon";

import { Switch } from "@/components/ui/switch";
import { popupMotion } from "@/components/ui/motion";
import { intlTag } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import {
  bucketFor,
  dismissNotification,
  markAllNotificationsRead,
  markNotificationRead,
  restoreNotification,
  setDoNotDisturb,
  unreadCount,
  useDoNotDisturb,
  useNotificationState,
  type NotificationBucket,
  type NotificationEntry,
} from "@/lib/notification-center";
import { cn } from "@/lib/utils";
import { Bell, CircleCheck, RotateCcw, X } from "@keyline-icons/react";
import { Hint } from "@/components/hint";

/* The bell at the foot of the sidebar and the history under it.
 *
 * The corner's two toast stacks (ui/toast.tsx) are for what is happening now:
 * they slide in, do their job and leave. This is the other half — what they
 * said, kept in this browser, including the ones that were dismissed and the
 * ones Do not disturb held back. Nothing here raises a toast: the bell only
 * opens this menu, and a click on a row only changes the stored record.
 *
 * Base UI's Menu, as the person menu uses: its positioner writes CSSOM, which
 * the admin CSP allows, and it opens upwards from the footer with an arrow at
 * the bell. The controls are Menu.Items with closeOnClick=false so the list
 * stays put while they are used. */

type Filter = "all" | "unread" | "dismissed";
const FILTERS: readonly Filter[] = ["all", "unread", "dismissed"];
const BUCKETS: readonly NotificationBucket[] = ["today", "yesterday", "earlier"];

function visible(entry: NotificationEntry, filter: Filter): boolean {
  if (filter === "unread") return !entry.dismissed && !entry.read;
  if (filter === "dismissed") return entry.dismissed;
  return true;
}

function Row({
  entry,
  clock,
}: {
  entry: NotificationEntry;
  clock: Intl.DateTimeFormat;
}) {
  const t = useT();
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

/** The sidebar's bell. Its trigger does one thing: open the history below. */
export function NotificationBell() {
  const t = useT();
  const locale = useLocale();
  const state = useNotificationState();
  const dnd = useDoNotDisturb();
  const [open, setOpen] = React.useState(false);
  const [filter, setFilter] = React.useState<Filter>("all");

  const unread = unreadCount(state);
  const label = unread > 0 ? t("notifications.openUnread", { count: unread }) : t("notifications.open");
  const clock = React.useMemo(
    () => new Intl.DateTimeFormat(intlTag(), { hour: "numeric", minute: "2-digit" }),
    [locale],
  );

  // The local day is read when the menu is open; a list left open across
  // midnight keeps its groups until it closes.
  const now = open ? Date.now() : 0;
  const groups = BUCKETS.map((key) => ({
    key,
    label: t(`notifications.group.${key}`),
    entries: state.entries.filter((entry) => bucketFor(entry.at, now) === key && visible(entry, filter)),
  })).filter((group) => group.entries.length > 0);

  const empty =
    filter === "unread"
      ? t("notifications.empty.unread")
      : filter === "dismissed"
        ? t("notifications.empty.dismissed")
        : t("notifications.empty.all");

  return (
    <Menu.Root open={open} onOpenChange={setOpen}>
      <Menu.Trigger
        data-testid="notification-bell"
        aria-label={label}
        title={label}
        className={cn(
          "relative flex size-9 shrink-0 items-center justify-center rounded-control text-muted",
          "hover:bg-surface hover:text-ink data-popup-open:bg-surface data-popup-open:text-ink",
          "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
        )}
      >
        <KeylineIcon icon={dnd ? X : Bell} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {unread > 0 && (
          <span
            data-testid="notification-unread-count"
            aria-hidden="true"
            className="absolute top-0.5 right-0.5 flex min-w-4 items-center justify-center rounded-full bg-accent px-1 text-[9px] leading-4 font-semibold text-surface tabular-nums"
          >
            {unread > 9 ? "9+" : unread}
          </span>
        )}
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Positioner side="top" align="end" sideOffset={10} collisionPadding={8} className="isolate z-50 outline-none">
          <Menu.Popup
            data-testid="notification-panel"
            data-slot="notification-center"
            className={cn(
              "flex w-[22rem] max-w-[calc(100vw-2rem)] flex-col rounded-card border border-line bg-sunk text-ink shadow-pop outline-none",
              popupMotion,
            )}
          >
            <Menu.Arrow className="size-2.5 overflow-visible" aria-hidden="true">
              <span className="block size-2.5 rotate-45 border-b border-r border-line bg-sunk" />
            </Menu.Arrow>
            <div className="flex items-center gap-2 px-3 pt-3 pb-2">
              <span className="flex-1 text-[13px] font-semibold">{t("notifications.title")}</span>
              <span className="text-[11px] text-faint">
                {unread > 0 ? t("notifications.summary", { count: unread }) : t("notifications.caughtUp")}
              </span>
            </div>
            <div
              role="group"
              aria-label={t("notifications.filter.label")}
              className="mx-2 flex gap-1 rounded-control border border-line bg-surface p-0.5"
            >
              {FILTERS.map((key) => (
                <Menu.Item
                  key={key}
                  closeOnClick={false}
                  onClick={() => setFilter(key)}
                  aria-pressed={filter === key}
                  data-notification-filter={key}
                  className={cn(
                    "flex-1 rounded-control px-2 py-1 text-center text-[11.5px] outline-none select-none",
                    "text-muted hover:text-ink data-highlighted:text-ink",
                    filter === key && "bg-accent text-surface data-highlighted:bg-accent data-highlighted:text-surface",
                  )}
                >
                  {t(`notifications.filter.${key}`)}
                </Menu.Item>
              ))}
            </div>
            <div className="mt-1 max-h-80 min-h-16 overflow-y-auto px-1.5 py-1">
              {groups.length === 0 && <p className="px-2 py-6 text-center text-[12px] text-muted">{empty}</p>}
              {groups.map((group) => (
                <section key={group.key} data-notification-group={group.key} className="mb-1 last:mb-0">
                  <h3 className="px-2 pt-1.5 pb-1 text-[10.5px] font-semibold tracking-[0.07em] text-faint uppercase">
                    {group.label}
                  </h3>
                  <div className="flex flex-col gap-0.5">
                    {group.entries.map((entry) => (
                      <Row key={entry.id} entry={entry} clock={clock} />
                    ))}
                  </div>
                </section>
              ))}
            </div>
            <Menu.Separator className="mx-2 my-1 h-px bg-line" />
            <Menu.Item
              closeOnClick={false}
              disabled={unread === 0}
              onClick={() => markAllNotificationsRead()}
              data-action="mark-all-read"
              className="mx-1 flex items-center gap-2 rounded-control px-2 py-1.5 text-[12px] text-muted outline-none select-none hover:bg-surface hover:text-ink data-highlighted:bg-surface data-highlighted:text-ink data-disabled:pointer-events-none data-disabled:opacity-45"
            >
              <KeylineIcon icon={CircleCheck} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              {t("notifications.markAllRead")}
            </Menu.Item>
            <div className="mx-2 mb-2 mt-1 flex items-start gap-3 rounded-control bg-surface px-2.5 py-2">
              <div className="min-w-0 flex-1">
                <Hint text={t("notifications.dnd.hint")} focusable={false}>
                  <label htmlFor="notification-dnd" className="block w-fit text-[12px] font-medium text-ink">
                    {t("notifications.dnd.label")}
                  </label>
                </Hint>
              </div>
              <Switch
                id="notification-dnd"
                size="sm"
                isSelected={dnd}
                onChange={setDoNotDisturb}
                aria-label={t("notifications.dnd.label")}
                data-testid="notification-dnd"
              />
            </div>
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}
