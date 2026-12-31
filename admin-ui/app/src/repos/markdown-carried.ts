/* The HTML a writer may use in Markdown that losos-mdx's own list has no
 * place for. The crate keeps a few plain elements and any `data-` attribute,
 * so the rest rides through it under those names and is read back when the
 * page is drawn (markdown-html.tsx), each value checked there again. */

/** What an element is called on its way through, by its own name. */
export const carriers: ReadonlyMap<string, string> = new Map([
  ["b", "span"],
  ["big", "span"],
  ["center", "div"],
  ["cite", "span"],
  ["dd", "div"],
  ["dfn", "span"],
  ["dl", "div"],
  ["dt", "div"],
  ["font", "span"],
  ["i", "span"],
  ["ins", "span"],
  ["picture", "span"],
  ["q", "span"],
  ["samp", "span"],
  ["source", "img"],
  ["strike", "span"],
  ["tfoot", "tbody"],
  ["tt", "span"],
  ["var", "span"],
  ["wbr", "img"],
]);

const attributes: ReadonlySet<string> = new Set(["align", "bgcolor", "color", "height", "media", "srcset", "style", "valign", "width"]);

const attribute = /([^\s"'<>/=]+)(\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'=<>`]+))?/gu;

/** Where the tag opened at `from` ends, or -1. A `>` in quotes is text. */
function tagEnd(html: string, from: number): number {
  let quote = "";
  for (let at = from; at < html.length; at++) {
    const char = html[at] ?? "";
    if (quote !== "") {
      if (char === quote) quote = "";
    } else if (char === ">") return at;
    else if (char === '"' || char === "'") quote = char;
  }
  return -1;
}

/** One tag, `<` to `>`, under the names the crate keeps. */
function carryTag(tag: string): string {
  const [head = "", close = "", written = ""] = /^<(\/?)([a-z][a-z0-9-]*)/iu.exec(tag) ?? [];
  if (written === "") return tag;
  const name = written.toLowerCase();
  const carrier = carriers.get(name);
  if (close !== "") return carrier === undefined ? tag : `</${carrier}>`;
  const cell = name === "td" || name === "th";
  const rest = tag.slice(head.length).replace(attribute, (whole, word: string, value: string | undefined) => {
    const key = word.toLowerCase();
    // The crate keeps a cell's `align` by itself.
    return attributes.has(key) && !(cell && key === "align") ? `data-md-${key}${value ?? ""}` : whole;
  });
  return carrier === undefined ? `<${written}${rest}` : `<${carrier} data-md-tag="${name}"${rest}`;
}

/** A piece of HTML under the names the crate keeps. A style sheet goes: it
 *  would style the page around the text, and is no text to read. */
export function carryHtml(html: string): string {
  let out = "";
  let at = 0;
  while (at < html.length) {
    const open = html.indexOf("<", at);
    if (open < 0) break;
    out += html.slice(at, open);
    if (html.startsWith("<!--", open)) {
      const end = html.indexOf("-->", open + 4);
      at = end < 0 ? html.length : end + 3;
      out += html.slice(open, at);
      continue;
    }
    if (!/^<\/?[a-z]/iu.test(html.slice(open, open + 3))) {
      out += "<";
      at = open + 1;
      continue;
    }
    const end = tagEnd(html, open);
    if (end < 0) return out + html.slice(open);
    const tag = html.slice(open, end + 1);
    at = end + 1;
    if (/^<style[\s/>]/iu.test(tag)) {
      const rest = /<\/style\s*>/iu.exec(html.slice(at));
      at = rest === null ? html.length : at + rest.index + rest[0].length;
      out += "<!-- -->";
      continue;
    }
    out += carryTag(tag);
  }
  return out + html.slice(at);
}
