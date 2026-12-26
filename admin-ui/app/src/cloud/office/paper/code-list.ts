import { suggestionIcon } from "@/components/editor/suggestion-icon";
import type { Choice } from "./code-words";
import "./code-list.css";

/* The list of suggestions over a document, drawn like the code editor's.
 * It belongs to the page and not to the text, which people edit together. */

enum Room {
  /** Pixels between the line and the list. */
  Gap = 4,
  /** No more than this many are drawn. */
  Most = 100,
}

export class CodeList {
  readonly #box = document.createElement("ul");
  #choices: readonly Choice[] = [];
  #at = 0;

  constructor(pick: (choice: Choice) => void) {
    this.#box.className = "paper-code-list";
    this.#box.id = "paper-code-list";
    this.#box.setAttribute("role", "listbox");
    // The text keeps the focus.
    this.#box.addEventListener("mousedown", (event) => {
      event.preventDefault();
      const row = (event.target as Element).closest("li");
      const choice = row === null ? undefined : this.#choices[[...this.#box.children].indexOf(row)];
      if (choice !== undefined) pick(choice);
    });
  }

  get chosen(): Choice | undefined {
    return this.#choices[this.#at];
  }

  /** The id of the chosen row, for the text's own description. */
  get active(): string {
    return `paper-code-${this.#at}`;
  }

  show(choices: readonly Choice[], line: { left: number; top: number; bottom: number }): void {
    this.#choices = choices.slice(0, Room.Most);
    this.#at = 0;
    this.#box.replaceChildren(...this.#choices.map(({ shown }, at) => this.#row(shown.label, shown.type, shown.detail, at)));
    if (!this.#box.isConnected) document.body.append(this.#box);
    this.#mark();
    const { width, height } = this.#box.getBoundingClientRect();
    const below = line.bottom + Room.Gap + height <= window.innerHeight || line.top < height;
    this.#box.style.left = `${Math.max(0, Math.min(line.left, window.innerWidth - width))}px`;
    this.#box.style.top = `${below ? line.bottom + Room.Gap : line.top - Room.Gap - height}px`;
  }

  move(by: number): void {
    this.#at = (this.#at + by + this.#choices.length) % this.#choices.length;
    this.#mark();
  }

  close(): void {
    this.#choices = [];
    this.#box.remove();
  }

  #row(label: string, sort: string | undefined, detail = "", at: number): HTMLElement {
    const row = document.createElement("li");
    row.id = `paper-code-${at}`;
    row.setAttribute("role", "option");
    const name = document.createElement("span");
    name.textContent = label;
    const more = document.createElement("i");
    more.textContent = detail;
    row.append(suggestionIcon(sort), name, more);
    return row;
  }

  #mark(): void {
    for (const [at, row] of [...this.#box.children].entries()) row.setAttribute("aria-selected", String(at === this.#at));
    this.#box.children[this.#at]?.scrollIntoView({ block: "nearest" });
  }
}
