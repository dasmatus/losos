/* What a page of Settings or the Store reads from the box before it draws.
 *
 * Each read says how to ask, what a refusal comes to, and how long until the
 * next question while something on the box is still moving. src/kept/ holds
 * the answers, so a page opened again draws at once and asks behind it. */
import * as React from "react";
import { isAbort, isUnauthorized } from "@/lib/api";
import { askAgain, keep, lastKept, readAhead, useKept, useKeptCard } from "@/kept/use-kept";
import { Pace, type Answer, type Load } from "@/kept/answer";
import { notPresent } from "./http";

export interface BoxRead<S> {
  key: string;
  load: Load<S>;
  /** Milliseconds until the next question after this answer, or null. */
  next: (state: S) => number | null;
  pace: Pace;
}

interface Ask<S> {
  /** `last` is what is on screen now, for an answer that builds on it. */
  ask: (last: S | undefined) => Promise<S>;
  refused: (error: unknown, last: S | undefined) => S;
  next?: (state: S) => number | null;
}

function made<S>(key: string, { ask, refused, next = () => null }: Ask<S>, pace: Pace): BoxRead<S> {
  const load: Load<S> = async (last) => {
    try {
      return await ask(last);
    } catch (error) {
      // The sign-in dialog is up for a 401; what was on screen stays behind it.
      if (last !== undefined && (isUnauthorized(error) || isAbort(error))) return last;
      return refused(error, last);
    }
  };
  return { key, load, next, pace };
}

/** What a page cannot be drawn without. */
export function pageRead<S>(key: string, ask: Ask<S>): BoxRead<S> {
  return made(key, ask, Pace.PatienceMs);
}

/** What a page waits for only a moment, and is drawn without if it is slow:
 *  an answer that comes from another box, an edge, or one part of a page. */
export function partRead<S>(key: string, ask: Ask<S>): BoxRead<S> {
  return made(key, ask, Pace.CardMs);
}

/** Send the question before the page that needs it is drawn. */
export function start<S>(read: BoxRead<S>): void {
  readAhead(read.key, read.load, read.pace);
}

function saidBy(error: unknown): string {
  return error instanceof Error ? error.message : "";
}

export type Failed = { kind: "failed"; message: string };

export function failed(error: unknown): Failed {
  return { kind: "failed", message: saidBy(error) };
}

/** A box too old for the route is not one that is broken. */
export function absentOrFailed(error: unknown): { kind: "unavailable" } | Failed {
  return notPresent(error) ? { kind: "unavailable" } : failed(error);
}

/** Asks again after each answer, for as long as the read wants to. */
function useNext<S>(read: BoxRead<S>, state: S | null, refresh: () => void): void {
  const wait = state === null ? null : read.next(state);
  React.useEffect(() => {
    if (wait === null) return;
    const timer = window.setTimeout(refresh, wait);
    return () => window.clearTimeout(timer);
  }, [state, wait, refresh]);
}

export interface PageState<S> {
  state: S;
  refresh: () => void;
  put: Answer<S>["put"];
}

/** The page's own answer: the page is not shown until it has one. */
export function usePageRead<S>(read: BoxRead<S>): PageState<S> {
  const { value: state, put, again } = useKept(read.key, read.load);
  const refresh = React.useCallback(() => void again(), [again]);
  useNext(read, state, refresh);
  return { state, refresh, put };
}

export interface PartState<S> {
  /** Null while the box has not said. */
  state: S | null;
  refresh: () => void;
  put: (next: S) => void;
}

export function usePartRead<S>(read: BoxRead<S>): PartState<S> {
  const state = useKeptCard(read.key, read.load);
  const { key } = read;
  const refresh = React.useCallback(() => void askAgain(key), [key]);
  const put = React.useCallback((next: S) => keep(key, next), [key]);
  useNext(read, state, refresh);
  return { state, refresh, put };
}

/** Read for a dialog when the pointer reaches the button that opens it. */
export function warm<S>(read: BoxRead<S>): void {
  if (lastKept<S>(read.key) === undefined) start(read);
}

/** For what is drawn outside a page's move, where a page must not be held: a
 *  dialog, a tile, a part that depends on another answer. What is known is
 *  drawn at once, then the new answer. Null until then, or while not `on`. */
export function useLooseRead<S>(read: BoxRead<S>, on = true): PartState<S> {
  const { key } = read;
  const [state, setState] = React.useState<S | null>(() => lastKept<S>(key) ?? null);
  const [round, setRound] = React.useState(0);
  React.useEffect(() => {
    if (!on) return;
    let live = true;
    const last = lastKept<S>(key);
    if (last !== undefined) setState(last);
    void read.load(last).then((now) => {
      if (!live) return;
      keep(key, now);
      setState(now);
    });
    return () => {
      live = false;
    };
  }, [read, key, on, round]);
  const refresh = React.useCallback(() => setRound((count) => count + 1), []);
  const put = React.useCallback(
    (next: S) => {
      keep(key, next);
      setState(next);
    },
    [key],
  );
  const shown = on ? state : null;
  useNext(read, shown, refresh);
  return { state: shown, refresh, put };
}
