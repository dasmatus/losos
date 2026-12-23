/* `<Issue>` and `<Board>` on the page while it is edited: drawn live from
 * LosOS Repos (repos/tracker/embed/), as the person editing sees them. The
 * caret steps over each as one piece; its props are under the bar when it
 * is selected (fields.tsx). */

import type { Node as PMNode } from "prosemirror-model";
import { Embed } from "@/repos/tracker/embed/mount";
import type { BoardProps } from "@/mdx/tracker-embed";
import type { NodeView } from "prosemirror-view";

/** A node view that needs only its node. */
type View = (node: PMNode) => NodeView;

function view(type: string, tag: "span" | "div", draw: (e: Embed, n: PMNode) => void): View {
  return (first) => {
    let node = first;
    const dom = document.createElement(tag);
    dom.className = tag === "span" ? "paper-issue" : "paper-board";
    dom.contentEditable = "false";
    const embed = new Embed(dom);
    draw(embed, node);
    return {
      dom,
      update(next) {
        if (next.type.name !== type) return false;
        if (!next.eq(node)) draw(embed, next);
        node = next;
        return true;
      },
      ignoreMutation: () => true,
      stopEvent: () => false,
      destroy: () => embed.close(),
    };
  };
}

export function trackerViews(): Record<string, View> {
  return {
    issue: view("issue", "span", (e, n) => e.issue(String(n.attrs["id"]), false)),
    board: view("board", "div", (e, n) => e.board(n.attrs as Partial<BoardProps>, false)),
  };
}
