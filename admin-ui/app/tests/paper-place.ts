/* Putting the caret or a selection on words in LosOS Office's page, and
 * waiting for the shared text to change, for the browser checks. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import type { Room } from './paper-cloud.ts';


/** Selects `words` in the page, or with `caret` puts the cursor right after
 * them, and waits until the editor has taken that selection in. Focusing the
 * page first and then waiting matters on a slow machine: the editor puts its
 * own selection back a moment after it gets focus, and a keystroke before it
 * reads the new one lands where the old one was. */
export async function place(page: Page, words: string, caret?: boolean) {
  for (let tries = 0; tries < 25; tries++) {
    const held = await page.evaluate(
      async ([w, caret]: [string, boolean | undefined]) => {
        const frame = () => new Promise<void>((r) => requestAnimationFrame(() => r()));
        const root = document.querySelector<HTMLElement>('[data-testid=paper-editor] .ProseMirror')!;
        if (document.activeElement !== root) {
          root.focus();
          await frame();
          await new Promise<void>((r) => setTimeout(r, 150));
        }
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let n = walk.nextNode(); n !== null; n = walk.nextNode()) {
          const at = (n as Text).data.indexOf(w);
          if (at < 0) continue;
          const r = document.createRange();
          r.setStart(n, caret ? at + w.length : at);
          r.setEnd(n, at + w.length);
          const changed = new Promise<void>((done) => document.addEventListener('selectionchange', () => done(), { once: true }));
          const s = getSelection()!;
          s.removeAllRanges();
          s.addRange(r);
          await changed;
          await frame();
          await new Promise<void>((done) => setTimeout(done, 150));
          // Still ours once the editor has had its turn. Compared by the text
          // before each end, not by node: the editor may draw the same place
          // as the end of the text node before it.
          const now = getSelection()!;
          if (now.rangeCount !== 1) return false;
          const before = (node: Node, offset: number): number => {
            const upTo = document.createRange();
            upTo.setStart(root, 0);
            upTo.setEnd(node, offset);
            return upTo.toString().length;
          };
          const got = now.getRangeAt(0);
          return (
            before(got.startContainer, got.startOffset) === before(r.startContainer, r.startOffset) &&
            before(got.endContainer, got.endOffset) === before(r.endContainer, r.endOffset)
          );
        }
        throw new Error(`no "${w}" on the page`);
      },
      [words, caret] as [string, boolean | undefined],
    );
    if (held) return;
  }
  throw new Error(`the editor kept its own selection over "${words}"`);
}

/** Puts the cursor right after `words` in the page. */
export const caretAfter = (page: Page, words: string) => place(page, words, true);

/** Selects `words` in the page, as a person drags over them. */
export const select = (page: Page, words: string) => place(page, words, false);

/** Waits until the room's text passes `test`. */
export async function roomHas(room: Room, test: (t: string) => boolean, what: string) {
  const until = Date.now() + 5000;
  while (Date.now() < until) {
    if (test(room.text())) return;
    await new Promise((r) => setTimeout(r, 50));
  }
  assert.fail(`${what}; the room holds:\n${room.text()}`);
}
