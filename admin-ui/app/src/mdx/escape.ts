/* Plain text and props as MDX reads them back, on their own so a page that
 * only writes a starter text (src/cloud/office/paper/new.ts) does not load
 * the editor's model to do it. */

/** Text as Markdown and MDX read it back as the same text. */
export function escapeText(text: string, lineStart: boolean): string {
  let out = text.replace(/[\\`*[\]<>{}~$|]/g, "\\$&");
  // Underscores only open emphasis at a word's edge.
  out = out.replace(/(^|[^\p{L}\p{N}])_|_(?=[^\p{L}\p{N}]|$)/gu, (m) => m.replace("_", "\\_"));
  out = out.replace(/&(?=[a-zA-Z#][a-zA-Z0-9]*;)/g, "\\&");
  if (lineStart) {
    out = out.replace(/^(\s*)([#+=-])/, "$1\\$2").replace(/^(\s*\d+)([.)])/, "$1\\$2");
  }
  return out;
}

/** `"` and `&` as the JSX reader decodes them; nothing else needs it. */
function attrValue(value: string): string {
  return value.replace(/&/g, "&amp;").replace(/"/g, "&quot;");
}

/** ` name="value"` for each prop with a value, ` name` for a flag that is
 * on, nothing for an empty or off one. */
export function props(list: [string, string | boolean | number | null | undefined][]): string {
  let out = "";
  for (const [name, value] of list) {
    if (value === true) out += ` ${name}`;
    else if (typeof value === "number") out += ` ${name}="${value}"`;
    else if (typeof value === "string" && value !== "") out += ` ${name}="${attrValue(value)}"`;
  }
  return out;
}
