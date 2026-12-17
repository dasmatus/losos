/* Printing prints a copy of the page on its own: the app around it is
 * hidden, and the editor's own strips (a component's label, the caret) are
 * left out by paper.css. The copy takes the document's look, and a letter
 * also gets its fold and hole marks. */

import type { EditorView } from "prosemirror-view";
import { drawMarks, type Letter } from "./letter";
import type { Kind } from "./new";

export function printCopy(view: EditorView, kind: Kind, letter: Letter | null, look: (copy: HTMLElement) => void): void {
  const copy = document.createElement("div");
  copy.className = `paper-print mdx-document paper-print-${kind}${letter === null ? "" : " paper-print-letter"}`;
  look(copy);
  const text = view.dom.cloneNode(true) as HTMLElement;
  text.removeAttribute("contenteditable");
  copy.append(text);
  drawMarks(copy, letter);
  document.body.append(copy);
  const done = () => {
    copy.remove();
    window.removeEventListener("afterprint", done);
  };
  window.addEventListener("afterprint", done);
  window.print();
}
