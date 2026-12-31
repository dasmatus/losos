import * as React from "react";
import { Pace, type Load } from "@/kept/answer";
import { askAgain, askShown, forget, keep, readAhead, useKept, useKeptAside, useKeptCard } from "@/kept/use-kept";
import { GitError } from "./ask";

/* How the pages of LosOS Repos read. Each question has a key that says all
 * it depends on (questions.ts), and its answer is kept between visits
 * (src/kept/). A refusal is an answer too: the page says it in its place. */

export interface Question<T> {
  key: string;
  load: () => Promise<T>;
  /** One the page is drawn without, if it is slow. */
  card?: boolean;
}

/** What LosOS Repos said: the answer, or why there is none. */
export interface Told<T> {
  data: T | null;
  error: unknown;
}

export interface Read<T> extends Told<T> {
  /** Ask again; what is on screen stays until the answer comes. */
  reload: () => Promise<void>;
  /** What the page itself made of the answer. */
  put: (change: (last: T) => T) => void;
}

/** A refusal says how things are now; a box out of reach or too busy to
 *  listen (408) says nothing, and leaves what it said last. */
function loading<T>({ load }: Question<T>): Load<Told<T>> {
  return async (last) => {
    try {
      return { data: await load(), error: null };
    } catch (error) {
      const refused = error instanceof GitError && error.status >= 400 && error.status < 500 && error.status !== 408;
      return !refused && last !== undefined && last.data !== null ? last : { data: null, error };
    }
  };
}

/** Ask now, for a page that is about to be shown. */
export function start(...questions: Question<unknown>[]): void {
  for (const question of questions) readAhead(question.key, loading(question), question.card === true ? Pace.CardMs : undefined);
}

/** What a page needs before it can draw. */
export function useRead<T>(question: Question<T>): Read<T> {
  const { value, put, again: reload } = useKept(question.key, loading(question));
  const change = React.useCallback(
    (next: (last: T) => T) => put((last) => (last.data === null ? last : { data: next(last.data), error: null })),
    [put],
  );
  return { data: value.data, error: value.error, reload, put: change };
}

/** What a part of a page shows; null when refused, or slow to come. */
export function useReadCard<T>(question: Question<T>): T | null {
  return useKeptCard(question.key, loading(question))?.data ?? null;
}

/** For a dialog, or a part that may come in later: never holds the page. */
export function useReadAside<T>(question: Question<T> | null): Told<T> & { reload: () => Promise<void> } {
  const { value, again } = useKeptAside(question?.key ?? null, question === null ? nobody : loading(question));
  return { data: value?.data ?? null, error: value?.error ?? null, reload: again };
}

const nobody = () => Promise.resolve({ data: null, error: null });

/** Ask again for what a change here has moved, wherever it is shown. */
export async function reread(...questions: Question<unknown>[]): Promise<void> {
  await Promise.all(questions.map(({ key }) => askAgain(key)));
}

/** Whether a question is about one repository: its key then names the owner
 *  and the repository first (questions.ts). */
function about(owner: string, repo: string): (key: string) => boolean {
  const named = JSON.stringify([owner, repo]).slice(0, -1);
  return (key) => /^git \S+ /u.test(key) && key.slice(key.indexOf(" ", 4) + 1).startsWith(named);
}

/** Ask again for all that is on screen about one repository. */
export function rereadShown(owner: string, repo: string): void {
  askShown(about(owner, repo));
}

/** A repository just made is not the one that had its name before. */
export function madeAnew(owner: string, repo: string): void {
  forget(about(owner, repo));
}

/** Keep an answer that came with another one. */
export function tell<T>(question: Question<T>, data: T): void {
  start(question);
  keep<Told<T>>(question.key, { data, error: null });
}
