import { parseMdx, type MdNode } from "@/mdx/wasm";
import { carryHtml } from "./markdown-carried";

/** Every piece of HTML in the parsed text, in the order it is written. */
function* pieces(node: MdNode): Generator<MdNode> {
  if (node.type === "html") yield node;
  for (const child of node.children ?? []) yield* pieces(child);
}

/** Markdown with the HTML in it under names losos-mdx keeps. Only what the
 *  parser reads as HTML changes: code that shows a tag stays as written. */
export function carryRaw(source: string): string {
  if (!/<\/?[a-z]/iu.test(source)) return source;
  let out = "";
  let at = 0;
  for (const { start, end } of pieces(parseMdx(source, "md").tree)) {
    out += source.slice(at, start) + carryHtml(source.slice(start, end));
    at = end;
  }
  return out + source.slice(at);
}
