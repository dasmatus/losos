/** The elements a page draws; any other one is left out, its text kept. */
export const drawnTags: ReadonlySet<string> = new Set([
  "a", "abbr", "aside", "blockquote", "br", "caption", "code", "del", "details", "div", "em", "figcaption", "figure",
  "footer", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr", "img", "input", "kbd", "li", "mark", "math", "mrow",
  "mi", "mn", "mo", "ms", "mtext", "mspace", "msup", "msub", "msubsup", "mfrac", "msqrt", "mroot", "mtable", "mtr",
  "mtd", "munderover", "munder", "mover", "mpadded", "mphantom", "mstyle", "merror", "semantics", "annotation",
  "nav", "ol", "p", "pre", "s", "section", "small", "span", "strong", "sub", "summary", "sup", "table", "tbody",
  "td", "th", "thead", "time", "tr", "u", "ul",
]);
