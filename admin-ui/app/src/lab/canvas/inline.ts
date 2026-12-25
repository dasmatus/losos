/* Inline Markdown in a card: bold, italic, strike, ==highlight==, `code`,
 * links, bare addresses, [[wiki links]] and @ tags (lib/mentions.ts), as a
 * small tree. markdown.ts builds the blocks around it. */

import { isMentionHref } from "@/lib/mentions";

export type Inline =
  | { k: "t"; text: string }
  | { k: "b" | "i" | "s" | "mark"; kids: Inline[] }
  | { k: "code"; text: string }
  | { k: "a"; href: string; kids: Inline[] }
  | { k: "wiki"; target: string; label: string }
  | { k: "at"; name: string }
  | { k: "file"; label: string; href: string };

/** An address a card may link to: the web and mail, nothing that runs. */
export function safeHref(href: string): string | null {
  const h = href.trim();
  return /^(https?:\/\/|mailto:)/i.test(h) ? h : null;
}

/* The marks, tried in order at each place one can start. A class with
 * static slots, not module constants, so the house rule on top-level
 * bindings holds. */
class Marks {
  static readonly #rules: [RegExp, (m: RegExpExecArray) => Inline | null][] = [
  [/`([^`\n]+)`/y, (m) => ({ k: "code", text: m[1]! })],
  [
    /\[@([^\]\n]+)\]\((\/[^)\s]*)\)/y,
    (m) => (isMentionHref(m[2]!) ? { k: "file", label: m[1]!.trim(), href: m[2]! } : null),
  ],
  // A sign-in name (backend/src/people.rs): not inside an address or a word.
  [/(?<![\w@./-])@([a-z](?:[a-z0-9._-]*[a-z0-9])?)/y, (m) => ({ k: "at", name: m[1]! })],
  [/\[\[([^\]|\n]+)(?:\|([^\]\n]+))?\]\]/y, (m) => ({ k: "wiki", target: m[1]!.trim(), label: (m[2] ?? m[1]!).trim() })],
  [
    /\[([^\]\n]+)\]\(([^)\s]+)\)/y,
    (m) => {
      const href = safeHref(m[2]!);
      return href ? { k: "a", href, kids: inline(m[1]!) } : { k: "t", text: m[1]! };
    },
  ],
  [/(https?:\/\/[^\s<>()]+[^\s<>().,;:!?'"])/y, (m) => ({ k: "a", href: m[1]!, kids: [{ k: "t", text: m[1]! }] })],
  [/\*\*(?=\S)([^\n]*?\S)\*\*/y, (m) => ({ k: "b", kids: inline(m[1]!) })],
  [/__(?=\S)([^\n]*?\S)__/y, (m) => ({ k: "b", kids: inline(m[1]!) })],
  [/~~(?=\S)([^\n]*?\S)~~/y, (m) => ({ k: "s", kids: inline(m[1]!) })],
  [/==(?=\S)([^\n]*?\S)==/y, (m) => ({ k: "mark", kids: inline(m[1]!) })],
  [/\*(?=[^\s*])([^*\n]*?[^\s*])\*/y, (m) => ({ k: "i", kids: inline(m[1]!) })],
  [/(?<![\w])_(?=[^\s_])([^_\n]*?[^\s_])_(?![\w])/y, (m) => ({ k: "i", kids: inline(m[1]!) })],
  ];

  /** The characters an inline mark can start with. */
  static readonly #starts = new Set(["`", "[", "h", "*", "_", "~", "=", "@"]);
  static get rules() { return Marks.#rules; }
  static get starts() { return Marks.#starts; }
}

export function inline(src: string): Inline[] {
  const out: Inline[] = [];
  let text = "";
  let i = 0;
  const flush = () => {
    if (text) out.push({ k: "t", text });
    text = "";
  };
  outer: while (i < src.length) {
    const ch = src[i]!;
    if (ch === "\\" && i + 1 < src.length && /[\\`*_~=[\]()#>-]/.test(src[i + 1]!)) {
      text += src[i + 1];
      i += 2;
      continue;
    }
    if (Marks.starts.has(ch)) {
      for (const [re, make] of Marks.rules) {
        re.lastIndex = i;
        const m = re.exec(src);
        if (m && m.index === i) {
          const node = make(m);
          if (node) {
            flush();
            out.push(node);
            i += m[0].length;
            continue outer;
          }
        }
      }
    }
    text += ch;
    i += 1;
  }
  flush();
  return out;
}

/** The words of an inline run, marks dropped. */
export function plain(kids: Inline[]): string {
  return kids
    .map((n) =>
      n.k === "t" || n.k === "code"
        ? n.text
        : n.k === "wiki"
          ? n.label
          : n.k === "at"
            ? `@${n.name}`
            : n.k === "file"
              ? `@${n.label}`
              : plain(n.kids),
    )
    .join("");
}
