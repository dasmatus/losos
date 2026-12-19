/* A numbered element the editor keeps as written (a `<Figure>` whose
 * caption is rich text, a `<Table>` it cannot draw) still takes its number
 * in losos-mdx. This reads that number's kind, caption and id the way
 * common's crates/mdx/src/figures/ does, so the editor counts it too and the page
 * shows the numbers an export prints. */

import type { MdNode } from "./wasm";

export type { MdNode };

export type RawNumber = readonly [kind: "figure" | "table" | "listing", caption: string, id: string];

/** A prop's text, as `Writer::attr` reads it: a flag is "", an expression nothing. */
function attr(node: MdNode, name: string): string | null {
  for (const a of node.attributes ?? []) {
    if (a.type !== "mdxJsxAttribute" || a.name !== name) continue;
    if (a.value === null || a.value === undefined) return "";
    return typeof a.value === "string" ? a.value : null;
  }
  return null;
}

function plainText(node: MdNode): string {
  if (node.type === "text" || node.type === "inlineCode" || node.type === "inlineMath") return node.value ?? "";
  if (node.type === "image") return node.alt ?? "";
  return (node.children ?? []).map(plainText).join("");
}

/** What a `<Figure>` with no `kind` is: one table or code block alone makes it that. */
function guessed(node: MdNode): RawNumber[0] {
  const body = (node.children ?? []).filter((c) => !(c.type === "text" && (c.value ?? "").trim() === ""));
  const only = body.length === 1 ? body[0]! : null;
  if (only === null) return "figure";
  if (only.type === "table" || (only.type.startsWith("mdxJsx") && only.name === "Table")) return "table";
  return only.type === "code" ? "listing" : "figure";
}

/** The number an element kept as written takes, or null. */
export function rawNumber(kept: MdNode): RawNumber | null {
  // Written on one line, the element is a paragraph's only child; losos-mdx
  // draws it as a block all the same.
  const node = kept.type === "paragraph" && kept.children?.length === 1 ? kept.children[0]! : kept;
  if (node.type !== "mdxJsxFlowElement" && node.type !== "mdxJsxTextElement") return null;
  let found: [RawNumber[0], string] | null = null;
  if (node.name === "Figure") {
    const own = attr(node, "kind");
    const hasSrc = attr(node, "src") !== null;
    const kind = own === "figure" || own === "table" || own === "listing" ? own : guessed(node);
    const caption = attr(node, "caption") ?? (hasSrc ? plainText(node).trim() : "");
    found = [hasSrc ? "figure" : kind, caption];
  } else if (node.name === "Table") {
    found = ["table", attr(node, "caption") ?? ""];
  } else if (node.name === "Chart") {
    found = ["figure", attr(node, "title") ?? ""];
  }
  return found === null || found[1].trim() === "" ? null : [found[0], found[1], attr(node, "id") ?? ""];
}
