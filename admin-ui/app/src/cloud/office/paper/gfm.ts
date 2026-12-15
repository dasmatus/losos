/* GitHub Flavored Markdown as it is typed and clicked on the page: an
 * address typed and followed by a space becomes a link (`https://…`,
 * `www.…`, `name@host`), as GFM reads it from the file, and a task's box
 * ticks and unticks with a click. */

import { InputRule, inputRules } from "prosemirror-inputrules";
import { Plugin } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { schema } from "@/mdx/schema";

/** The link a typed address stands for. */
function hrefOf(address: string): string {
  if (address.startsWith("www.")) return `http://${address}`;
  return /^https?:\/\//.test(address) ? address : `mailto:${address}`;
}

export function autolinks() {
  const link = schema.marks["link"]!;
  return inputRules({
    rules: [
      // An address and the character typed after it; its last character
      // is not punctuation that GFM leaves outside the link.
      new InputRule(/(?:^|[\s(*_~])((?:https?:\/\/|www\.)[^\s<>]*[^\s<>.,:;!?"')\]]|[\w.+-]+@[\w-]+(?:\.[\w-]+)+)([\s.,:;!?])$/, (state, match, _start, end) => {
        const address = match[1]!;
        const typed = match[2]!;
        const from = end - address.length;
        const $from = state.doc.resolve(from);
        if ($from.parent.type.spec.code === true || link.isInSet($from.marks())) return null;
        const tr = state.tr.addMark(from, end, link.create({ href: hrefOf(address) }));
        return tr.insertText(typed, end).removeStoredMark(link);
      }),
    ],
  });
}

/** A click on a task's box ticks it; anywhere else in the item, the
 * caret goes where it was clicked as usual. */
function toggleTask(view: EditorView, event: MouseEvent): boolean {
  if (!view.editable) return false;
  const li = (event.target as HTMLElement).closest("li.paper-task");
  if (!(li instanceof HTMLElement) || !view.dom.contains(li)) return false;
  // The box is drawn left of the item's text (paper.css, li.paper-task::before).
  if (event.clientX >= li.getBoundingClientRect().left) return false;
  const pos = view.posAtDOM(li, 0) - 1;
  const item = view.state.doc.nodeAt(pos);
  if (item === null || item.type !== schema.nodes["list_item"] || item.attrs["checked"] === null) return false;
  view.dispatch(view.state.tr.setNodeMarkup(pos, undefined, { ...item.attrs, checked: item.attrs["checked"] !== true }));
  event.preventDefault();
  return true;
}

export function taskBoxes() {
  return new Plugin({ props: { handleDOMEvents: { mousedown: toggleTask } } });
}
