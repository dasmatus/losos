/* What the live Markdown editor draws in place of marks. */

import { EditorView, WidgetType } from "@codemirror/view";

export class BulletWidget extends WidgetType {
  override eq(): boolean {
    return true;
  }

  override toDOM(): HTMLElement {
    const span = document.createElement("span");
    span.className = "cm-md-list";
    span.textContent = "•";
    return span;
  }
}

export class CheckboxWidget extends WidgetType {
  readonly #pos: number;
  get pos() { return this.#pos; }
  readonly #checked: boolean;
  get checked() { return this.#checked; }
  constructor(
    pos: number,
    checked: boolean,
  ) {
    super();
    this.#pos = pos;
    this.#checked = checked;
  }

  override eq(other: WidgetType): boolean {
    return other instanceof CheckboxWidget && other.pos === this.#pos && other.checked === this.#checked;
  }

  override toDOM(view: EditorView): HTMLElement {
    const span = document.createElement("span");
    span.className = "cm-md-task";
    span.setAttribute("role", "checkbox");
    span.setAttribute("aria-checked", this.#checked ? "true" : "false");
    span.addEventListener("mousedown", (event) => {
      event.preventDefault();
      event.stopPropagation();
      const raw = view.state.doc.sliceString(this.#pos, this.#pos + 3);
      if (!/^\[(?:x|X| )\]$/.test(raw)) return;
      const checked = raw.charAt(1).toLowerCase() === "x";
      view.dispatch({
        changes: { from: this.#pos + 1, to: this.#pos + 2, insert: checked ? " " : "x" },
        userEvent: "input",
      });
    });
    return span;
  }
}

export class MentionWidget extends WidgetType {
  readonly #raw: string;
  get raw() { return this.#raw; }
  readonly #label: string;
  get label() { return this.#label; }
  constructor(
    raw: string,
    label: string,
  ) {
    super();
    this.#raw = raw;
    this.#label = label;
  }

  override eq(other: WidgetType): boolean {
    return other instanceof MentionWidget && other.raw === this.#raw && other.label === this.#label;
  }

  override toDOM(): HTMLElement {
    const span = document.createElement("span");
    span.className = "cm-md-mention";
    span.setAttribute("data-mention-raw", this.#raw);
    span.textContent = this.#label;
    return span;
  }
}
