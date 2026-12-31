import { carriers } from "./markdown-carried";

/** The elements a page draws; any other one is left out, its text kept. */
export const drawnTags: ReadonlySet<string> = new Set([
  "a", "abbr", "aside", "b", "blockquote", "br", "caption", "cite", "code", "dd", "del", "dfn", "details", "div", "dl", "dt", "em", "figcaption", "figure",
  "footer", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr", "i", "img", "input", "ins", "kbd", "li", "mark", "math", "mrow",
  "mi", "mn", "mo", "ms", "mtext", "mspace", "msup", "msub", "msubsup", "mfrac", "msqrt", "mroot", "mtable", "mtr",
  "mtd", "munderover", "munder", "mover", "mpadded", "mphantom", "mstyle", "merror", "semantics", "annotation",
  "nav", "ol", "p", "pre", "q", "s", "samp", "section", "small", "span", "strong", "sub", "summary", "sup", "table", "tbody",
  "td", "tfoot", "th", "thead", "time", "tr", "u", "ul", "var", "wbr",
]);

/** What an element HTML no longer has is drawn as. */
const older: ReadonlyMap<string, string> = new Map([["big", "span"], ["center", "div"], ["font", "span"], ["picture", "span"], ["strike", "s"], ["tt", "code"]]);

const looks: ReadonlyMap<string, string> = new Map([["big", "text-[1.2em]"], ["center", "text-center"], ["dt", "font-semibold"], ["dd", "pl-5"]]);

/** What the writer called `el`, if the crate had to rename it. */
function calledBy(el: Element): string {
  const name = el.getAttribute("data-md-tag") ?? "";
  return carriers.get(name) === el.localName ? name : el.localName;
}

/** The element to draw for `el`. */
export function tagOf(el: Element): string {
  const name = calledBy(el);
  return older.get(name) ?? name;
}

/** The classes that give `el` the look its name asks for. */
export function classOf(el: Element): string | undefined {
  return looks.get(calledBy(el));
}
