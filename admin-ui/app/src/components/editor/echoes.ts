import { EditorView } from "@codemirror/view";
import type { Extension } from "@codemirror/state";

/* The page hears of each change and hands the text back. On a busy computer
 * it hands back an older text than the one on screen, and writing that one
 * would drop the last letters and move the cursor to the start. */

export class Echoes {
  /** What the page was told and has not handed back yet, oldest first. */
  #told: string[] = [];

  tell(text: string): void {
    this.#told.push(text);
  }

  /** Whether a text is one the page was told; it has then seen all before it. */
  hears(text: string): boolean {
    const at = this.#told.lastIndexOf(text);
    this.#told = at === -1 ? [] : this.#told.slice(at + 1);
    return at !== -1;
  }

  /** Tells the page of each change. */
  reports(tell: (text: string) => void): Extension {
    return EditorView.updateListener.of((update) => {
      if (!update.docChanged) return;
      const text = update.state.doc.toString();
      this.tell(text);
      tell(text);
    });
  }

  /** Shows a text that came from outside, such as a build that finished. */
  show(view: EditorView, text: string): void {
    if (this.hears(text) || view.state.doc.toString() === text) return;
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
  }
}
