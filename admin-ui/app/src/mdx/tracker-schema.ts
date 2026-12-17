/* The editor's nodes for LosOS Repos's issues in a document: `<Issue id>`
 * inside a line, `<Board>` a block of its own. Both are one piece the
 * caret steps over; the page draws them live (office/paper/tracker-views.ts). */

import type { Node as PMNode, NodeSpec, NodeType } from "prosemirror-model";
import { props } from "./escape";
import { fits, type Attrs } from "./jsx-props";
import type { MdNode } from "./raw-number";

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

/** An issue or a board as the file's text, or null for any other node. */
export function trackerMdx(node: PMNode): string | null {
  const attr = (name: string) => String(node.attrs[name] ?? "");
  if (node.type.name === "issue") return `<Issue${props([["id", attr("id")]])} />`;
  if (node.type.name === "board") return `<Board${props(boardAttrNames().map((name) => [name, attr(name)]))} />`;
  return null;
}

/** A `<Board>` read from the file, or null when its props are not the
 *  ones it takes or it holds anything. */
export function trackerBlock(attrs: Attrs, children: MdNode[], board: NodeType): PMNode[] | null {
  const allowed = { project: "text", state: "text", assignee: "text", label: "text", q: "text", layout: ["list", "board"], title: "text", limit: "number" } as const;
  if (!fits(attrs, allowed) || children.length > 0) return null;
  return [board.create(attrs)];
}
