/* How an event repeats: said in words, and read back from the event form. */

import type { CalendarFreq, CalendarRepeat } from "@/lib/calendar-types";
import type { MessageKey } from "@/lib/i18n";
import type { T } from "./event";
import { WEEKDAYS, dayDate, offsetOn, weekdayCode } from "./time";

/** What the event form holds about the repeat. */
export interface RepeatForm {
  freq: CalendarFreq | "none";
  days: string[];
  until: string;
  startDay: string;
}

/** The repeat to save. The form has no field for the interval or the count,
 * so `before`, the event's own repeat, keeps them for as long as they fit:
 * the interval until the frequency changes, the count until a last day is set. */
export function repeatOf(form: RepeatForm, before: CalendarRepeat | undefined): CalendarRepeat | undefined {
  if (form.freq === "none") return undefined;
  const same = before?.freq === form.freq ? before : undefined;
  const repeat: CalendarRepeat = { freq: form.freq, interval: same?.interval ?? 1 };
  if (form.freq === "weekly") repeat.days = form.days.length > 0 ? form.days : [weekdayCode(form.startDay)];
  if (form.until !== "") {
    repeat.until = form.until;
    repeat.offset = offsetOn(form.until);
  } else if (same?.count !== undefined) {
    repeat.count = same.count;
  }
  return repeat;
}

/** How an event repeats, in a few words. */
export function repeatText(r: CalendarRepeat | undefined, repeats: boolean, locale: string, t: T): string | null {
  if (r === undefined) return repeats ? t("calendar.repeat.custom") : null;
  const every = t(`calendar.repeat.every.${r.freq}` as MessageKey, { count: r.interval ?? 1 });
  const names = new Intl.DateTimeFormat(locale, { weekday: "short" });
  const days =
    r.freq === "weekly" && (r.days?.length ?? 0) > 0
      ? ` (${WEEKDAYS.filter((d) => r.days?.includes(d))
          .map((d) => names.format(new Date(2026, 9, 19 + WEEKDAYS.indexOf(d))))
          .join(", ")})`
      : "";
  const until =
    r.until !== undefined
      ? `, ${t("calendar.repeat.untilText", { day: new Intl.DateTimeFormat(locale, { dateStyle: "medium" }).format(dayDate(r.until)) })}`
      : r.count !== undefined
        ? `, ${t("calendar.repeat.countText", { count: r.count })}`
        : "";
  return `${every}${days}${until}`;
}
