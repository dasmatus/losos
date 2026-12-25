/* The Markdown a card holds, as Obsidian writes it: headings, paragraphs,
 * lists with task boxes, quotes and callouts (`> [!note] Title`), code,
 * rules, and inline bold, italic, strike, ==highlight==, `code`, links,
 * bare addresses and [[wiki links]], plus @ tags (lib/mentions.ts): `@eva`
 * for a person and `[@plan.canvas](/diagrams?file=...)` for a file.
 * Parsed to a small tree that two readers share: the card on the canvas
 * (md-view.tsx) and the export, which sets the same tree as SVG text.
 *
 * Nothing here makes HTML from the card's words: the tree becomes React
 * elements or SVG text, so a card cannot carry markup or script. */

import { type Inline, inline, plain } from "./inline";

export interface Item {
  kids: Inline[];
  /** null: no box; true or false: a task, done or not. */
  task: boolean | null;
  depth: number;
}

export type Block =
  | { k: "h"; level: number; kids: Inline[] }
  | { k: "p"; kids: Inline[] }
  | { k: "ul" | "ol"; items: Item[]; start: number }
  | { k: "quote"; callout: string | null; title: Inline[] | null; blocks: Block[] }
  | { k: "code"; text: string }
  | { k: "hr" };

/* A list line. A class slot, not a module constant (the house rule). */
class Lines {
  static readonly #list = /^(\s*)([-*+]|\d{1,9}[.)])\s+(?:\[([ xX])\]\s+)?(.*)$/;
  static get list() { return Lines.#list; }
}

export function parse(src: string): Block[] {
  const lines = src.replace(/\r\n?/g, "\n").split("\n");
  const blocks: Block[] = [];
  let para: string[] = [];
  const endPara = () => {
    if (para.length) blocks.push({ k: "p", kids: inline(para.join("\n")) });
    para = [];
  };
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]!;
    const fence = /^\s*(```|~~~)/.exec(line);
    if (fence) {
      endPara();
      const body: string[] = [];
      i += 1;
      while (i < lines.length && !lines[i]!.trimStart().startsWith(fence[1]!)) body.push(lines[i++]!);
      blocks.push({ k: "code", text: body.join("\n") });
      continue;
    }
    if (!line.trim()) {
      endPara();
      continue;
    }
    const h = /^(#{1,6})\s+(.*?)\s*#*\s*$/.exec(line);
    if (h) {
      endPara();
      blocks.push({ k: "h", level: h[1]!.length, kids: inline(h[2]!) });
      continue;
    }
    if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(line)) {
      endPara();
      blocks.push({ k: "hr" });
      continue;
    }
    if (/^\s*>/.test(line)) {
      endPara();
      const body: string[] = [];
      while (i < lines.length && /^\s*>/.test(lines[i]!)) body.push(lines[i++]!.replace(/^\s*>\s?/, ""));
      i -= 1;
      const c = /^\[!(\w+)\][+-]?\s*(.*)$/.exec(body[0] ?? "");
      if (c) {
        blocks.push({
          k: "quote",
          callout: c[1]!.toLowerCase(),
          title: inline(c[2] || c[1]!.charAt(0).toUpperCase() + c[1]!.slice(1).toLowerCase()),
          blocks: parse(body.slice(1).join("\n")),
        });
      } else blocks.push({ k: "quote", callout: null, title: null, blocks: parse(body.join("\n")) });
      continue;
    }
    const li = Lines.list.exec(line);
    if (li) {
      endPara();
      const ordered = /\d/.test(li[2]!);
      const items: Item[] = [];
      const start = ordered ? parseInt(li[2]!, 10) : 1;
      while (i < lines.length) {
        const m = Lines.list.exec(lines[i]!);
        if (!m || /\d/.test(m[2]!) !== ordered) break;
        items.push({
          kids: inline(m[4]!),
          task: m[3] === undefined ? null : m[3] !== " ",
          depth: Math.min(3, Math.floor(m[1]!.replace(/\t/g, "  ").length / 2)),
        });
        i += 1;
      }
      i -= 1;
      blocks.push({ k: ordered ? "ol" : "ul", items, start });
      continue;
    }
    para.push(line);
  }
  endPara();
  return blocks;
}

/** A card's first line of words: what a screen reader and a small card say. */
export function firstLine(src: string): string {
  for (const b of parse(src)) {
    if (b.k === "h" || b.k === "p") return plain(b.kids).split("\n")[0] ?? "";
    if (b.k === "ul" || b.k === "ol") return plain(b.items[0]?.kids ?? []);
  }
  return "";
}
