import { Pace, type Load } from "@/kept/answer";
import { readAhead, useKeptAside, useKeptCard } from "@/kept/use-kept";
import { Reading, readings } from "./reading";
import { mayBeSomeone } from "@/lib/session";

/* What one card of the Overview has read: still reading, nothing to show
 * because the app is not on this box (or the person may not use it), or
 * the value. A card that is `absent` draws nothing at all, so a box
 * without LosOS Cloud or Chat shows no dead card. */
export type Loaded<T> = { state: "loading" } | { state: "absent" } | { state: "ready"; value: T };

/** For a part that comes in when it has its answer and holds nothing back: a
 *  card over the page, a list beside it. `key` says all that `load` reads.
 *  Behind the sign-in there is nobody to read for. */
export function useLoaded<T>(key: string, ask: boolean, load: () => Promise<T>): Loaded<T> {
  const { value } = useKeptAside<{ value: T } | null>(ask ? key : null, card(() => signedIn().then(load)));
  if (!ask || value === null) return { state: "absent" };
  return value === undefined ? { state: "loading" } : { state: "ready", value: value.value };
}

/** What a card of the Overview reads. The page is drawn once with it in
 *  place, and at once on the next visit; `null` is a card with nothing to
 *  show, or one too slow to hold the page for. */
export function useCard<T>(name: string, ask: boolean, load: () => Promise<T>): T | null {
  return useKeptCard<{ value: T } | null>(ask ? `home ${name}` : "home absent", ask ? card(load) : absent)?.value ?? null;
}

/** Ask for every card at once, before the page that holds them is drawn. */
export function readCards(): void {
  for (const name of readings()) readAhead(`home ${name}`, card<unknown>(Reading[name]), Pace.CardMs);
}

async function signedIn(): Promise<void> {
  if (!(await mayBeSomeone())) throw new Error("signed out");
}

const absent = () => Promise.resolve(null);

function card<T>(load: () => Promise<T>): Load<{ value: T } | null> {
  return (last) => load().then((value) => ({ value }), () => last ?? null);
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
