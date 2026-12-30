// Finds words drawn in the palette's grays, `muted` and `faint`, in the
// sources of every LosOS screen. Icons, borders, placeholders and controls
// that are switched off may be gray.
import { type Tag, Tags } from "./tags.ts";

export type Finding = { line: number; said: string };

export class GrayText {
  readonly #gray = /(?<![\w:/-])text-(?:muted-foreground|muted|faint|glyph|ink\/\d+|\[var\(--(?:muted|faint)\)\])(?![\w-])/g;
  readonly #ownColour = /(?<![\w:/-])(?:text-(?:ink|accent|ok|warn|crit|person|surface)|sr-only)(?![\w-])/;
  readonly #icon = /(?:Icon|Glyph|Spinner|Mark)$|^(?:svg|g|path|circle|rect|line|input|textarea|hr)$/;

  /** The files this rule reads: what a screen of LosOS is drawn from. */
  static reads(path: string): boolean {
    if (/(^|\/)tests?(\/|\.)|_tests\.rs$/.test(path)) return false;
    if (/^admin-ui\/app\/.*\.(tsx|ts|css|html)$/.test(path)) return !/^admin-ui\/app\/(scripts|compiler|src-tauri)\//.test(path);
    return /^(backend\/(plugins|src)|modules|edge\/(registrar\/src|vercel\/public))\/.*\.(rs|css|html|nix)$/.test(path);
  }

  /** The words an element says itself: not those of a child with a colour
   *  of its own, and not the conditions around a child. Under `glyph` an
   *  expression is taken for the icon it is handed. */
  #says(body: string, glyph: boolean): boolean {
    const tags = new Tags(body).all();
    let rest = "";
    let from = 0;
    for (const tag of tags) {
      if (tag.start < from) continue;
      rest += body.slice(from, tag.start);
      const opening = body.slice(tag.start, tag.end + 1);
      const inner = new Tags(body).body(tag);
      // `<Masked text={…} />` draws words this file does not hold.
      if (tag.closed && /^[A-Z][^]*?\s(?!className|size|strokeWidth)[a-z]\w*=/.test(opening.slice(1)) && !this.#icon.test(tag.name) && !this.#ownColour.test(opening)) return true;
      if (!this.#ownColour.test(opening) && this.#says(inner, glyph)) return true;
      from = tag.closed ? tag.end + 1 : tag.end + 1 + inner.length + tag.name.length + 3;
      rest += "\u0000";
    }
    rest = (rest + body.slice(from)).replace(/\{?\/\*[\s\S]*?\*\/\}?/g, "");
    if (/\bt\(\s*["'`]/.test(rest)) return true;
    const spoken = rest.replace(/\{([^{}]|\{[^{}]*\})*\}/g, (part) => (glyph || part.includes("\u0000") ? "" : part));
    return /[\p{L}\p{N}]/u.test(spoken);
  }

  #inTag(source: string, tag: Tag, glyph: boolean): boolean {
    if (this.#icon.test(tag.name)) return false;
    return (tag.closed && !glyph) || this.#says(new Tags(source).body(tag), glyph);
  }

  #script(source: string): Finding[] {
    const tags = new Tags(source).all();
    const found: Finding[] = [];
    for (const match of source.matchAll(this.#gray)) {
      const line = source.lastIndexOf("\n", match.index) + 1;
      const before = source.slice(line, match.index);
      if (/^\s*(\/\/|\*|\/\*)/.test(before) || /\bdisabled(?: === true)? && "[^"]*$/.test(before)) continue;
      const tag = tags.findLast((one) => one.start < match.index && match.index < one.end);
      // A list of classes outside an element: `text-glyph` is what it
      // says when only an icon is drawn with it.
      const glyph = match[0].endsWith("glyph");
      const flagged = tag === undefined ? !glyph : this.#inTag(source, tag, glyph);
      if (flagged) found.push(GrayText.#at(source, match.index, match[0]));
    }
    return found;
  }

  #rust(source: string): Finding[] {
    return [...source.matchAll(this.#gray)]
      .filter((match) => !match[0].endsWith("glyph"))
      .filter((match) => !/\bicon\([^;]*$/.test(source.slice(Math.max(0, match.index - 200), match.index).split(".class(").pop() ?? ""))
      .map((match) => GrayText.#at(source, match.index, match[0]));
  }

  #styles(source: string): Finding[] {
    const rule = /([^{}]*)\{+([^{}]*)\}/g;
    const found: Finding[] = [];
    for (const match of source.matchAll(rule)) {
      const selector = (match[1] ?? "").replace(/\/\*[\s\S]*?\*\//g, "").trim();
      if (/::(placeholder|marker|before|after)$|\bsvg$|-(icon|mark|grip|glyph)$|:disabled$/.test(selector)) continue;
      for (const colour of (match[2] ?? "").matchAll(/(?<![-\w])color:\s*var\(--(?:muted|faint)\b/g)) {
        found.push(GrayText.#at(source, match.index + (match[1] ?? "").length + 1 + colour.index, colour[0]));
      }
    }
    return found;
  }

  static #at(source: string, index: number, said: string): Finding {
    return { line: source.slice(0, index).split("\n").length, said };
  }

  scan(path: string, source: string): Finding[] {
    if (/\.tsx?$/.test(path)) return this.#script(source);
    const inRust = path.endsWith(".rs") ? this.#rust(source) : [];
    return [...inRust, ...this.#styles(source)];
  }
}
