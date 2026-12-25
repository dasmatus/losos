/* Issues and boards drawn into DOM the page does not render with React:
 * the editor's node views and losos-mdx's HTML of a slide. Each gets a
 * root of its own; the i18n store and the tracker API are global, so no
 * provider is needed. */

import * as React from "react";
import { createRoot, type Root } from "react-dom/client";
import { boardPropsOf, type BoardProps } from "@/mdx/tracker-embed";
import { BoardView } from "./board-view";
import { IssueChip } from "./issue-chip";

export class Embed {
  private readonly root: Root;

  readonly #host: HTMLElement;
  get host() { return this.#host; }
  constructor(host: HTMLElement) {
    this.#host = host;
    this.root = createRoot(host);
  }

  issue(id: string, linked: boolean): void {
    this.root.render(<IssueChip id={id} linked={linked} />);
  }

  board(props: Partial<BoardProps>, linked: boolean): void {
    this.root.render(<BoardView props={props} linked={linked} />);
  }

  /** After React is done with what it is drawing now. */
  close(): void {
    queueMicrotask(() => this.root.unmount());
  }

  /** Draws every issue and board losos-mdx wrote inside `el` live, and
   *  hands back what puts them away. */
  static islands(el: HTMLElement): () => void {
    const made: Embed[] = [];
    for (const a of el.querySelectorAll<HTMLElement>("a.mdx-issue[data-issue]")) {
      const host = document.createElement("span");
      a.replaceWith(host);
      const e = new Embed(host);
      e.issue(a.dataset["issue"] ?? "", true);
      made.push(e);
    }
    for (const d of el.querySelectorAll<HTMLElement>("div.mdx-board")) {
      const props = boardPropsOf(d);
      d.replaceChildren();
      const e = new Embed(d);
      e.board(props, true);
      made.push(e);
    }
    return () => made.forEach((e) => e.close());
  }
}

/** Draws `html`'s issues and boards live while the element is shown. */
export function useIslands(ref: React.RefObject<HTMLElement | null>, html: string, on: boolean): void {
  React.useEffect(() => {
    const el = ref.current;
    if (!on || el === null) return;
    return Embed.islands(el);
  }, [ref, html, on]);
}
