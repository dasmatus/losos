/* The editor's nodes for LosOS Repos's issues in a document: `<Issue id>`
 * inside a line, `<Board>` a block of its own. Both are one piece the
 * caret steps over; the page draws them live (office/paper/tracker-views.tsx). */

import type { NodeSpec } from "prosemirror-model";

/** A `<Board>`'s props, each "" when the file leaves it out. */
export function boardAttrNames(): readonly string[] {
  return ["project", "state", "assignee", "label", "q", "layout", "title", "limit"];
}

export function trackerNodes(): Record<string, NodeSpec> {
  return {
    issue: {
      group: "inline",
      inline: true,
      atom: true,
      attrs: { id: { default: "" } },
      toDOM: (n) => ["span", { class: "mdx-issue" }, String(n.attrs["id"])],
    },
    board: {
      group: "block",
      atom: true,
      attrs: Object.fromEntries(boardAttrNames().map((k) => [k, { default: "" }])),
      toDOM: () => ["div", { class: "mdx-board" }],
    },
  };
}
