/* A chart on the page while it is edited. Its drawing is losos-mdx's
 * (the same SVG the box's HTML and an export carry), taken out of the
 * chart rendered alone; chart-motion draws it in when it comes on screen
 * and moves it to new values as its fields change. A chart that only
 * names a sheet shows a sketch of bars and the sheet's address. */

import type { Node as PMNode } from "prosemirror-model";
import type { NodeView } from "prosemirror-view";
import { morph, watchCharts } from "@/mdx/chart-motion";
import { block } from "@/mdx/to-mdx";
import { renderMdx } from "@/mdx/wasm";
import type { ViewContext } from "./views";

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls !== undefined) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}

/** The SVG and key losos-mdx draws for `node`, or nulls when it has no
 * data that reads. */
function drawing(node: PMNode): { svg: SVGSVGElement | null; legend: HTMLElement | null } {
  if (String(node.attrs["data"]).trim() === "") return { svg: null, legend: null };
  const t = document.createElement("template");
  try {
    // losos-mdx's output: sanitized by its allowlist, nothing runs.
    t.innerHTML = renderMdx(block(node), "mdx").html;
  } catch {
    return { svg: null, legend: null };
  }
  return {
    svg: t.content.querySelector<SVGSVGElement>("svg.mdx-chart-plot"),
    legend: t.content.querySelector<HTMLElement>(".mdx-chart-legend"),
  };
}

/** The sketch a chart from a sheet shows: bars and the sheet's address. */
function sketch(node: PMNode): HTMLElement[] {
  const bars = el("div", "paper-chart-bars");
  for (let i = 0; i < 5; i++) bars.append(el("span"));
  const range = String(node.attrs["range"]);
  return [bars, el("p", "paper-chart-source", `${String(node.attrs["src"])}${range ? ` · ${range}` : ""}`)];
}

export function chartView(ctx: ViewContext) {
  return (first: PMNode): NodeView => {
    const dom = el("figure", "mdx-chart paper-chart");
    let shown = first;
    let stop = () => {};
    const fill = (node: PMNode, moving: boolean) => {
      dom.dataset["type"] = String(node.attrs["type"]);
      const { svg, legend } = drawing(node);
      for (const c of [...dom.children]) if (!(c instanceof SVGSVGElement)) c.remove();
      if (moving) morph(dom, svg);
      else if (svg !== null) dom.append(svg);
      if (svg === null) dom.append(...sketch(node));
      if (legend !== null) dom.append(legend);
      const title = String(node.attrs["title"]);
      dom.append(el("figcaption", undefined, title !== "" ? title : ctx.label("chart")));
    };
    fill(first, false);
    if (dom.querySelector("svg") !== null) stop = watchCharts(dom);
    return {
      dom,
      update(next) {
        if (next.type.name !== "chart") return false;
        if (next.eq(shown)) return true;
        const had = dom.querySelector("svg") !== null;
        fill(next, true);
        shown = next;
        if (!had && dom.querySelector("svg") !== null) {
          stop();
          stop = watchCharts(dom);
        }
        return true;
      },
      ignoreMutation: () => true,
      destroy: () => stop(),
    };
  };
}
