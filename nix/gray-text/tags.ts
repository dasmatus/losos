// Reads the opening tags of a TSX source, and what an element holds. It
// reads characters, not a syntax tree, which is enough to tell a word from
// an icon.

export type Tag = { name: string; start: number; end: number; closed: boolean };

export class Tags {
  readonly #source: string;

  constructor(source: string) {
    this.#source = source;
  }

  /** Where the tag that starts at `start` ends: the `>` outside braces and
   *  quotes. An apostrophe inside a comment does not open a quote. */
  static endOf(source: string, start: number): number {
    let depth = 0;
    let quote = "";
    for (let index = start; index < source.length; index += 1) {
      const char = source[index] ?? "";
      if (quote !== "") {
        if (char === "\\") index += 1;
        else if (char === quote) quote = "";
      } else if (source.startsWith("/*", index)) index = source.indexOf("*/", index) + 1 || source.length;
      else if (depth > 0 && source.startsWith("//", index)) index = source.indexOf("\n", index);
      else if (/["'`]/.test(char)) quote = char;
      else if (char === "{") depth += 1;
      else if (char === "}") depth -= 1;
      else if (char === ">" && depth === 0) return index;
    }
    return source.length;
  }

  /** The opening tags, in order. `x < y` and a generic are not one. */
  all(): Tag[] {
    const found: Tag[] = [];
    for (const match of this.#source.matchAll(/(?<![\w.)\]])<([A-Za-z][\w.]*)(?=[\s/>])/g)) {
      const end = Tags.endOf(this.#source, match.index);
      found.push({ name: match[1] ?? "", start: match.index, end, closed: this.#source[end - 1] === "/" });
    }
    return found;
  }

  /** What stands between an opening tag and its own closing tag. */
  body(tag: Tag): string {
    if (tag.closed) return "";
    const name = tag.name.replaceAll(".", "\\.");
    const edge = new RegExp(`<${name}(?=[\\s/>])|</${name}\\s*>`, "g");
    edge.lastIndex = tag.end;
    let depth = 1;
    for (let match = edge.exec(this.#source); match !== null; match = edge.exec(this.#source)) {
      if (match[0].startsWith("</")) depth -= 1;
      else if (this.#source[Tags.endOf(this.#source, match.index) - 1] !== "/") depth += 1;
      if (depth === 0) return this.#source.slice(tag.end + 1, match.index);
    }
    return this.#source.slice(tag.end + 1);
  }
}
