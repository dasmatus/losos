import * as React from "react";
import { getMe, subscribeAuth } from "@/lib/api";
import { Pace, type Answer, type Held, type Load } from "./answer";
import { Kept } from "./kept";

const kept = new Kept();

/* What was kept belongs to whoever is signed in. */
let whose: string | null = null;
subscribeAuth(() => {
  const me = getMe();
  const now = me === null ? null : `${me.name ?? ""} ${String(me.spareKey)}`;
  // Learning who it is after the first questions went out changes nobody.
  if (whose !== null && now !== whose) kept.clear();
  whose = now;
});

/** The box has not answered a page's question in time. The page's boundary
 *  (page-boundary.tsx) says so, and draws the page once `answer` comes. */
export class NoAnswer extends Error {
  readonly #answer: Pick<Answer<unknown>, "held" | "subscribe">;

  constructor(answer: Pick<Answer<unknown>, "held" | "subscribe">) {
    super("the box has not answered");
    this.#answer = answer;
  }

  /** Calls `draw` once the answer is there after all. */
  whenAnswered(draw: () => void): () => void {
    const look = () => {
      if (this.#answer.held() !== null) draw();
    };
    look();
    return this.#answer.subscribe(look);
  }
}

export interface InHand<T> {
  value: T;
  /** Change it here, before or instead of asking the box. */
  put: Answer<T>["put"];
  /** Ask the box again; what is on screen stays until it answers. */
  again: () => Promise<void>;
}

/** Start reading `key` before the page that shows it is opened. */
export function readAhead<T>(key: string, load: Load<T>, patience?: Pace): void {
  kept.of(key, load, patience);
}

/** What a page needs before it can draw. While it is on its way the page is
 *  not shown at all: the one before it stays on screen (lib/screens.ts).
 *  `load` may use only what `key` names. A new key keeps the old answer
 *  until its own has come. */
export function useKept<T>(key: string, load: Load<T>): InHand<T> {
  React.useSyncExternalStore(kept.subscribe, kept.cleared);
  const asked = kept.of(key, load);
  const shown = React.useDeferredValue(key);
  const answer = (shown === key ? undefined : kept.find<T>(shown)) ?? asked;
  const held = React.useSyncExternalStore(answer.subscribe, answer.held);
  React.useEffect(() => answer.refresh(), [answer]);
  const again = React.useCallback(() => answer.ask(), [answer]);
  // Leaves the page undrawn until `ready` settles. Never skip it: React finds
  // its place among the hooks after it by this call when it draws again.
  React.use(answer.ready);
  const come = held ?? answer.held();
  if (come !== null) return { value: come.value, put: answer.put, again };
  throw answer.failed()?.error ?? new NoAnswer(answer);
}

/** The same for one card of a page: the page waits for it only a moment, and
 *  is drawn without it (null) if it is slow or refused. It comes in when it
 *  has its answer. */
export function useKeptCard<T>(key: string, load: Load<T>): T | null {
  React.useSyncExternalStore(kept.subscribe, kept.cleared);
  const answer = kept.of(key, load, Pace.CardMs);
  const held = React.useSyncExternalStore(answer.subscribe, answer.held);
  React.useEffect(() => answer.refresh(), [answer]);
  React.use(answer.ready);
  return (held ?? answer.held())?.value ?? null;
}

/** What `key` last answered, for a part of a page that draws without it. */
export function lastKept<T>(key: string): T | undefined {
  return kept.find<T>(key)?.held()?.value;
}

/** Ask the box again for `key`, for a part of a page that draws without it. */
export async function askAgain(key: string): Promise<void> {
  await kept.find(key)?.ask();
}

/** Ask the box again for what is on screen, of the keys `about` takes. */
export function askShown(about: (key: string) => boolean): void {
  kept.askShown(about);
}

/** Forget what the box said for the keys `about` takes, none of it on screen. */
export function forget(about: (key: string) => boolean): void {
  kept.forget(about);
}

/** Keep an answer the page read by itself. */
export function keep<T>(key: string, value: T): void {
  kept.of<T>(key, () => Promise.resolve(value)).put(value);
}

export interface Aside<T> {
  /** Undefined until the box has answered. */
  value: T | undefined;
  again: () => Promise<void>;
}

/** For what must not hold a page back: the sidebar, a dialog, a part drawn
 *  into a document. It is drawn without the answer until it comes, and keeps
 *  the last one while the next is on its way. A null `key` asks nothing. */
export function useKeptAside<T>(key: string | null, load: Load<T>): Aside<T> {
  React.useSyncExternalStore(kept.subscribe, kept.cleared);
  const answer = key === null ? null : kept.of(key, load);
  const held = React.useSyncExternalStore(answer?.subscribe ?? neverTold, answer?.held ?? nothingHeld);
  const [last, setLast] = React.useState<Held<T> | null>(null);
  if (held !== null && held !== last) setLast(held);
  React.useEffect(() => answer?.refresh(), [answer]);
  const again = React.useCallback(() => answer?.ask() ?? Promise.resolve(), [answer]);
  return { value: answer === null ? undefined : (held ?? last)?.value, again };
}

const neverTold = () => () => {};
const nothingHeld = () => null;

/** Forget the questions the box refused, so the next visit asks again. */
export function forgetRefused(): void {
  kept.forgetRefused();
}

/** Forget every answer, on a page that has no `me` to tell who is there. */
export function forgetAll(): void {
  kept.clear();
}
