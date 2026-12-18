/* The editor's table cells (schema.ts): a cell and a header cell each hold
 * one paragraph, with the spans and alignment losos-mdx's `<Cell>` takes,
 * drawn as the same attributes and class. */

import type { DOMOutputSpec, NodeSpec } from "prosemirror-model";

function cellAttrs() {
  return {
    colspan: { default: 1 },
    rowspan: { default: 1 },
    colwidth: { default: null },
    align: { default: null as string | null },
  };
}

function cellDOM(tag: string) {
  return (n: { attrs: Record<string, unknown> }): DOMOutputSpec => {
    const a: Record<string, string> = {};
    if (n.attrs["colspan"] !== 1) a["colspan"] = String(n.attrs["colspan"]);
    if (n.attrs["rowspan"] !== 1) a["rowspan"] = String(n.attrs["rowspan"]);
    if (n.attrs["align"]) a["class"] = `is-align-${String(n.attrs["align"])}`;
    return [tag, a, 0];
  };
}

export function cellNodes(): Record<string, NodeSpec> {
  return {
    table_cell: {
      content: "paragraph",
      attrs: cellAttrs(),
      tableRole: "cell",
      isolating: true,
      toDOM: cellDOM("td"),
      parseDOM: [{ tag: "td" }],
    },
    table_header: {
      content: "paragraph",
      attrs: cellAttrs(),
      tableRole: "header_cell",
      isolating: true,
      toDOM: cellDOM("th"),
      parseDOM: [{ tag: "th" }],
    },
  };
}
