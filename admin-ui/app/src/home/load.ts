import * as React from "react";
import { mayBeSomeone } from "@/lib/session";

/* What one card of the Overview has read: still reading, nothing to show
 * because the app is not on this box (or the person may not use it), or
 * the value. A card that is `absent` draws nothing at all, so a box
 * without LosOS Cloud or Chat shows no dead card. */
export type Loaded<T> = { state: "loading" } | { state: "absent" } | { state: "ready"; value: T };

/** Read once when `ask` turns true; read again when `again` changes. Behind
 *  the sign-in there is nobody to read for. */
export function useLoaded<T>(
  ask: boolean,
  load: (signal: AbortSignal) => Promise<T>,
  again: unknown = null,
): Loaded<T> {
  const [loaded, setLoaded] = React.useState<Loaded<T>>({ state: "loading" });
  const read = React.useRef(load);
  read.current = load;
  React.useEffect(() => {
    if (!ask) {
      setLoaded({ state: "absent" });
      return;
    }
    const controller = new AbortController();
    mayBeSomeone(controller.signal)
      .then((someone) => (someone ? read.current(controller.signal) : Promise.reject(new Error("signed out"))))
      .then((value) => {
        if (!controller.signal.aborted) setLoaded({ state: "ready", value });
      })
      .catch(() => {
        if (!controller.signal.aborted) setLoaded({ state: "absent" });
      });
    return () => controller.abort();
  }, [ask, again]);
  return loaded;
}

/** "3 minutes ago", "yesterday": `when` (ms since 1970) against now. */
export function ago(when: number, locale: string): string {
  const seconds = Math.round((when - Date.now()) / 1000);
  const steps: [Intl.RelativeTimeFormatUnit, number][] = [
    ["second", 60],
    ["minute", 60],
    ["hour", 24],
    ["day", 7],
    ["week", 4.35],
    ["month", 12],
    ["year", Number.POSITIVE_INFINITY],
  ];
  const format = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
  let value = seconds;
  for (const [unit, size] of steps) {
    if (Math.abs(value) < size) return format.format(Math.round(value), unit);
    value /= size;
  }
  return format.format(Math.round(value), "year");
}
