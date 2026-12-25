/* A task picked in the palette, carried to the page that can do it.
 *
 * The task waits in sessionStorage, so it survives a page load between the
 * admin pages and LosOS Cloud. It is never in the address: a link from
 * somewhere else must not be able to press a button here. */

import { appActions, subscribeAppActions } from "./app-actions";
import { type Task, taskById, taskControl } from "./tasks";

enum Name {
  Stored = "losos-task",
}

enum Wait {
  /** How long a page may take to draw the control. */
  Longest = 60_000,
}

interface Waiting {
  id: string;
  until: number;
}

function read(): { task: Task; until: number } | null {
  try {
    const waiting = JSON.parse(sessionStorage.getItem(Name.Stored) ?? "null") as Waiting | null;
    const task = waiting === null ? undefined : taskById(waiting.id);
    if (waiting === null || task === undefined || !(waiting.until > Date.now())) return null;
    return { task, until: Math.min(waiting.until, Date.now() + Wait.Longest) };
  } catch {
    return null;
  }
}

function forget(): void {
  try {
    sessionStorage.removeItem(Name.Stored);
  } catch {
    /* no storage, nothing kept */
  }
}

/** Presses a control the way a person does: a field is only focused. */
export function press(control: HTMLElement): void {
  control.scrollIntoView({ block: "nearest" });
  control.focus({ preventScroll: true });
  if (!control.matches("input:not([role=switch]), textarea, select")) control.click();
}

/** Does the task if this page can right now. */
function doHere(task: Task): boolean {
  const own = appActions()?.actions.find((action) => action.id === task.id && action.hidden !== true);
  if (own !== undefined) {
    own.run();
    return true;
  }
  const control = document.querySelector<HTMLElement>(taskControl(task));
  if (control === null || control.matches(":disabled, [aria-disabled=true]")) return false;
  press(control);
  return true;
}

class Watch {
  static #stop: (() => void) | null = null;
  static get stop() { return Watch.#stop; }

  /** Waits for the task's control. Leaving its page, or starting to do
   *  something else on it, lets the task go. */
  static start(): void {
    Watch.#stop?.();
    const waiting = read();
    if (waiting === null) return forget();
    const { task, until } = waiting;
    let arrived = false;
    const bare = (path: string): string => path.replace(/\/+$/, "");
    const isThere = (): boolean => bare(window.location.pathname) === bare(task.path);
    const look = (): void => {
      const there = isThere();
      if (!there && arrived) return end();
      arrived ||= there;
      if (!there || document.querySelector("dialog:modal") !== null) return;
      if (doHere(task)) end();
    };
    const busy = (event: Event): void => {
      if (isThere() && event.isTrusted && !(event instanceof KeyboardEvent && event.repeat)) end();
    };
    const changes = new MutationObserver(look);
    const quiet = subscribeAppActions(look);
    const timer = window.setTimeout(() => end(), until - Date.now());
    const end = (): void => {
      Watch.#stop?.();
      forget();
    };
    Watch.#stop = () => {
      Watch.#stop = null;
      changes.disconnect();
      quiet();
      window.clearTimeout(timer);
      window.removeEventListener("pointerdown", busy, true);
      window.removeEventListener("keydown", busy, true);
    };
    changes.observe(document.body, { childList: true, subtree: true, attributeFilter: ["disabled", "aria-disabled", "open"] });
    window.addEventListener("pointerdown", busy, true);
    window.addEventListener("keydown", busy, true);
    look();
  }
}

/** Starts a task: at once when this page can, and true; else it waits for
 *  its page, which the caller opens. */
export function startTask(id: string): boolean {
  const task = taskById(id);
  if (task === undefined || doHere(task)) return true;
  try {
    sessionStorage.setItem(Name.Stored, JSON.stringify({ id, until: Date.now() + Wait.Longest } satisfies Waiting));
  } catch {
    return false;
  }
  Watch.start();
  return false;
}

/** Picks up what the page before this one left. Returns the undo. */
export function followTasks(): () => void {
  Watch.start();
  return () => Watch.stop?.();
}
