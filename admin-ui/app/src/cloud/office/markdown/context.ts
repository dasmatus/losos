/* What a right-click in the Markdown editor lands on: the link under the
 * pointer, if any. Pure: one line of text in, no imports.
 *
 * A Markdown link `[label](href)`, an autolink `<https://…>` or a bare
 * http(s) URL whose span contains `offset` gives its target (`wiki: false`);
 * for `[label](href)` the href is group 2 with any `"title"` suffix and
 * surrounding `<>` stripped and trimmed. A wiki link `[[Note]]`,
 * `[[Note|alias]]` or `[[Note#Heading]]` gives the part before `|`
 * (`wiki: true`). Anything else gives null. */

// `[label](href …)`, the href in group 2 with an optional `"title"` and `<>`.
const MD_LINK = /\[([^\]]*)\]\(([^)]*)\)/g;
// An autolink `<https://…>`, the target in group 1.
const AUTOLINK = /<(https?:\/\/[^\s<>]+)>/gi;
// A wiki link `[[Note]]`, `[[Note|alias]]`, `[[Note#Heading]]`.
const WIKI = /\[\[([^[\]]+)\]\]/g;
// A bare http(s) URL.
const URL = /\bhttps?:\/\/[^\s<>]+/gi;

function inside(m: RegExpMatchArray, offset: number): boolean {
  const at = m.index ?? 0;
  return at <= offset && offset <= at + m[0].length;
}

/** The href inside `[label](…)`, a `"title"` after it and `<>` around it
 * taken off, trimmed. */
function linkTarget(raw: string): string {
  let href = raw.trim();
  href = href.replace(/\s+"[^"]*"\s*$/, "").trim();
  if (href.length >= 2 && href.startsWith("<") && href.endsWith(">")) href = href.slice(1, -1).trim();
  return href;
}

export function linkAt(text: string, offset: number): { href: string; wiki: boolean } | null {
  for (const m of text.matchAll(MD_LINK)) {
    if (inside(m, offset)) return { href: linkTarget(m[2] ?? ""), wiki: false };
  }
  for (const m of text.matchAll(AUTOLINK)) {
    if (inside(m, offset)) return { href: (m[1] ?? "").trim(), wiki: false };
  }
  for (const m of text.matchAll(WIKI)) {
    if (inside(m, offset)) return { href: (m[1] ?? "").split("|")[0] ?? "", wiki: true };
  }
  for (const m of text.matchAll(URL)) {
    if (inside(m, offset)) return { href: m[0], wiki: false };
  }
  return null;
}
