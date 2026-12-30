/* What a page of LosOS Cloud reads before it is drawn, kept by src/kept/: a
 * page seen before is drawn at once and asked for again behind it. */
import * as React from "react";
import { lastKept, readAhead, useKept } from "@/kept/use-kept";
import { CloudError } from "./error";
import { useRevision } from "./store";

/** One thing to read, and the name that says all it depends on. */
export interface Question<T> {
  key: string;
  ask: () => Promise<T>;
}

/** The answer, or why there is none. */
export type Read<T> = { value: T; error: null } | { value: null; error: unknown };

/** Whether the box was out of reach, and so said nothing of what was asked. */
function unreached(error: unknown): boolean {
  if (!(error instanceof CloudError)) return true;
  return error.status === 0 || (error.status >= 502 && error.status <= 504);
}

async function settle<T>(ask: () => Promise<T>, last: Read<T> | undefined): Promise<Read<T>> {
  try {
    return { value: await ask(), error: null };
  } catch (error) {
    // What was read before stays while the box is away.
    return last?.error === null && unreached(error) ? last : { value: null, error };
  }
}

/** Start reading for a page before it is opened. */
export function begin<T>({ key, ask }: Question<T>): void {
  readAhead<Read<T>>(key, (last) => settle(ask, last));
}

/** What a page has read already, for a dialog, which never waits. */
export function known<T>({ key }: Question<T>): T | null {
  return lastKept<Read<T>>(key)?.value ?? null;
}

/** A question that needs somebody signed in, and nobody is: LosOS Login's
 *  page takes over. Not while asking, since a link only pointed at asks too. */
export function useSignIn(error: unknown): void {
  const signedOut = error instanceof CloudError && error.status === 401;
  React.useEffect(() => {
    if (signedOut) window.location.reload();
  }, [signedOut]);
}

export type Answered<T> = Read<T> & { again: () => Promise<void> };

/** Read it for the page on screen, when the page is opened. */
export function useAnswer<T>({ key, ask }: Question<T>): Answered<T> {
  const { value: read, again } = useKept<Read<T>>(key, (last) => settle(ask, last));
  useSignIn(read.error);
  return { ...read, again };
}

/** The same, and again whenever a file of the person's changes. */
export function useRead<T>(question: Question<T>): Answered<T> {
  const answered = useAnswer(question);
  const { again } = answered;
  const revision = useRevision();
  const seen = React.useRef(revision);
  React.useEffect(() => {
    if (seen.current === revision) return;
    seen.current = revision;
    void again();
  }, [revision, again]);
  return answered;
}
