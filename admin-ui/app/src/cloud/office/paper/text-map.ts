/* Places in the page, matched to places in its Markdown. */

import type { Node as PMNode } from "prosemirror-model";

/** Where a page position falls in the text, and back. Each top-level
 * block's place in the text is known exactly; inside one, the block's
 * visible characters are matched in order against its text, which is
 * right for the caret in anything but a raw element. */
export class TextMap {
  readonly #doc: PMNode;
  get doc() { return this.#doc; }
  readonly #text: string;
  get text() { return this.#text; }
  readonly #starts: number[];
  constructor(
    doc: PMNode,
    text: string,
    starts: number[],
  ) {
    this.#doc = doc;
    this.#text = text;
    this.#starts = starts;
  }

  private blockAt(pos: number): { index: number; offset: number } {
    let offset = 0;
    for (let i = 0; i < this.#doc.childCount; i++) {
      const size = this.#doc.child(i).nodeSize;
      if (pos < offset + size || i === this.#doc.childCount - 1) return { index: i, offset };
      offset += size;
    }
    return { index: 0, offset: 0 };
  }

  private blockText(index: number): string {
    const end = this.#starts[index + 1] ?? this.#text.length;
    return this.#text.slice(this.#starts[index] ?? 0, end);
  }

  toText(pos: number): number {
    if (this.#doc.childCount === 0) return 0;
    const { index, offset } = this.blockAt(pos);
    const visible = this.#doc.textBetween(offset, Math.min(pos, offset + this.#doc.child(index).nodeSize), "\n", "￼");
    const text = this.blockText(index);
    let at = 0;
    for (const ch of visible) {
      const found = text.indexOf(ch, at);
      if (found < 0) break;
      at = found + 1;
    }
    return (this.#starts[index] ?? 0) + at;
  }

  toPos(index: number): number {
    let i = 0;
    while (i + 1 < this.#starts.length && (this.#starts[i + 1] ?? 0) <= index) i++;
    let offset = 0;
    for (let k = 0; k < i; k++) offset += this.#doc.child(k).nodeSize;
    const node = this.#doc.child(i);
    const text = this.blockText(i).slice(0, index - (this.#starts[i] ?? 0));
    // How many of the block's characters come before `index`.
    let want = 0;
    let at = 0;
    const visible = this.#doc.textBetween(offset, offset + node.nodeSize, "\n", "￼");
    for (const ch of visible) {
      const found = text.indexOf(ch, at);
      if (found < 0) break;
      at = found + 1;
      want++;
    }
    // The page position after that many characters.
    let pos = offset + 1;
    let seen = 0;
    node.descendants((child, p) => {
      if (seen >= want) return false;
      if (child.isText) {
        const len = child.text?.length ?? 0;
        if (seen + len >= want) {
          pos = offset + 1 + p + (want - seen);
          seen = want;
          return false;
        }
        seen += len;
        pos = offset + 1 + p + len;
      } else if (child.isLeaf) {
        seen++;
        pos = offset + 1 + p + child.nodeSize;
      }
      return true;
    });
    return Math.min(pos, offset + node.nodeSize - 1);
  }
}
