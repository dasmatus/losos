/* Another person's caret in the text, with their name. */

import { WidgetType } from "@codemirror/view";
import { type Accent } from "./people";

export class Caret extends WidgetType {
  readonly #accent: Accent;
  get accent() { return this.#accent; }
  readonly #name: string;
  get name() { return this.#name; }
  constructor(
    accent: Accent,
    name: string,
  ) {
    super();
    this.#accent = accent;
    this.#name = name;
  }

  override toDOM(): HTMLElement {
    const caret = document.createElement("span");
    caret.className = `cm-who-caret cm-who-${this.#accent}`;
    caret.setAttribute("aria-hidden", "true");
    // Zero-width joiners keep the caret from breaking the line around it.
    caret.append("⁠");
    const label = document.createElement("span");
    label.className = "cm-who-name";
    label.textContent = this.#name;
    caret.append(label, "⁠");
    return caret;
  }

  override eq(other: Caret): boolean {
    return other.accent === this.#accent && other.name === this.#name;
  }

  override ignoreEvent(): boolean {
    return true;
  }
}
