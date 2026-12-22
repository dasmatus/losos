/* The buttons and switches of the page on screen, as rows of the palette, so
 * every page has its actions here without listing them. A row presses the
 * control itself: whatever the control asks first, it still asks. */

import { t } from "@/lib/i18n";
import { CirclePlay } from "@keyline-icons/react";
import { appActions } from "./app-actions";
import { press } from "./handoff";
import type { Item } from "./items";
import { fold } from "./match";
import { taskOf, taskWords } from "./tasks";

enum Find {
  Page = "[data-shell-body] > main",
  /** A bare button is a row to open, unless it is named or a task's. */
  Controls = "button[data-slot=button], button[aria-label], input[role=switch], [data-task]",
  /** Only make sense beside the row they belong to, or open where they are. */
  Aside = "li, tr, form, dialog, [role=dialog], [role=row], [role=option], [role=listbox], [role=menu], [role=tablist], [role=radiogroup], [role=alert], [role=status], [data-private]",
  /** Not read as part of a name. */
  Silent = "kbd, svg, [aria-hidden=true]",
  Off = ":disabled, [aria-disabled=true], [aria-haspopup], [inert] *",
}

enum Most {
  /** Letters of a name: a longer one is text, not a button. */
  Letters = 60,
  /** Of the page's own controls, before anything is typed. */
  Unasked = 5,
}

function plain(element: Element): string {
  const copy = element.cloneNode(true) as Element;
  for (const silent of copy.querySelectorAll(Find.Silent)) silent.remove();
  return (copy.textContent ?? "").replace(/\s+/g, " ").trim();
}

function nameOf(control: HTMLElement): string {
  const label = control.getAttribute("aria-label");
  if (label !== null) return label.trim();
  if (!(control instanceof HTMLInputElement)) return plain(control);
  return [...(control.labels ?? [])].map(plain).find((text) => text !== "") ?? "";
}

/** The words beside a control: its row's title, else its section's. */
function besides(control: HTMLElement, name: string): string | undefined {
  const row = control.parentElement?.querySelector(":scope > * > p, :scope > * > label");
  const heading = control.closest("section")?.querySelector("h2");
  return [row, heading].map((found) => (found ? plain(found) : "")).find((text) => text !== "" && text !== name && text.length <= Most.Letters);
}

function rowOf(control: HTMLElement, index: number): Item | null {
  const task = taskOf(control);
  const isSwitch = control instanceof HTMLInputElement;
  const name = task === undefined ? nameOf(control) : t(task.title);
  if (name === "" || name.length > Most.Letters) return null;
  const on = isSwitch && control.checked;
  return {
    id: `page-control-${index}`,
    group: "here",
    title: isSwitch ? t(on ? "palette.turnOff" : "palette.turnOn", { name }) : name,
    location: task === undefined ? besides(control, name) : undefined,
    icon: task?.icon ?? CirclePlay,
    words: task === undefined ? besides(control, name) : taskWords(task),
    careful: isSwitch || /\b(bg|text)-crit\b/.test(control.className),
    target: { kind: "run", run: () => press(control) },
  };
}

function usable(control: HTMLElement): boolean {
  if (control.matches(Find.Off)) return false;
  if (taskOf(control) !== undefined) return true;
  // React Aria hides a switch's input and draws its label instead.
  const drawn = control instanceof HTMLInputElement ? control.closest("label") : control;
  return control.closest(Find.Aside) === null && drawn?.checkVisibility({ visibilityProperty: true }) === true;
}

function pageControls(): Item[] {
  const page = document.querySelector(Find.Page);
  if (page === null) return [];
  return [...page.querySelectorAll<HTMLElement>(Find.Controls)].filter(usable).flatMap((control, index) => rowOf(control, index) ?? []);
}

/** What the open app offers: its own list first, then the rest of what is
 *  on the page (a few, unless `every`), each name once. */
export function hereItems(every: boolean): Item[] {
  const own: Item[] = (appActions()?.actions ?? [])
    .filter((action) => action.hidden !== true && (every || action.whenTyped !== true))
    .map((action) => ({
      id: `here-${action.id}`,
      group: "here",
      title: action.title,
      icon: action.icon,
      keys: action.keys,
      words: action.words,
      careful: action.careful,
      target: { kind: "run", run: action.run },
    }));
  const names = new Set<string>();
  const page = pageControls();
  return [...own, ...(every ? page : page.slice(0, Most.Unasked))].filter((item) => !names.has(fold(item.title)) && names.add(fold(item.title)));
}
