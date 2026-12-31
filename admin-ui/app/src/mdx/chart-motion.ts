/* Charts that move. losos-mdx draws every chart as finished SVG
 * (common's crates/mdx/src/figures/chart.rs), which is all a page with no script
 * shows. Here that drawing is animated: drawn in when it comes on screen,
 * or each time a slide shows it, and moved from the old values to the new
 * ones when its data changes in the editor. Only the Web Animations API
 * and classes in chart.css, so the admin pages' CSP (no style element,
 * no style attribute) holds. With reduced motion nothing moves.
 *
 * A figure's `data-chart` says where it is: "waiting" until it is seen,
 * "drawing" or "moving" while it animates, "drawn" after. */

/** What one mark looked like before its data changed. */
interface Shape {
  kind: string;
  /** A bar's bottom edge and height, a dot's centre. */
  edge: number;
  size: number;
  /** A line's or area's path, a slice's dashes. */
  path: string;
  dash: string;
  offset: string;
}

function still(): boolean {
  return typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function marks(root: ParentNode | null): SVGElement[] {
  return root === null ? [] : [...root.querySelectorAll<SVGElement>(".mdx-chart-marks > *")];
}

function kindOf(m: Element): string {
  return ["bar", "line", "area", "dot", "slice"].find((k) => m.classList.contains(`mdx-chart-${k}`)) ?? "";
}

function num(m: Element, name: string): number {
  return Number(m.getAttribute(name) ?? "0");
}

function shapeOf(m: Element): Shape {
  const kind = kindOf(m);
  const neg = m.classList.contains("mdx-chart-neg");
  return {
    kind: neg ? "neg" : kind,
    edge: kind === "dot" ? num(m, "cy") : num(m, "y") + (neg ? 0 : num(m, "height")),
    size: num(m, "height"),
    path: m.getAttribute("d") ?? "",
    dash: m.getAttribute("stroke-dasharray") ?? "",
    offset: m.getAttribute("stroke-dashoffset") ?? "0",
  };
}

function ease(duration: number, delay: number): KeyframeAnimationOptions {
  return { duration, delay, easing: "cubic-bezier(0.2, 0.7, 0.2, 1)", fill: "backwards" };
}

/** Marks `fig` drawn once every animation in `runs` has ended. */
function settle(fig: HTMLElement, runs: Animation[]): void {
  if (runs.length === 0) {
    fig.dataset["chart"] = "drawn";
    return;
  }
  Promise.all(runs.map((a) => a.finished)).then(
    () => (fig.dataset["chart"] = "drawn"),
    () => {},
  );
}

/** One mark drawn from nothing: a bar grows from its base, a line is
 * traced, a slice sweeps round from where the one before it ends. */
function growIn(m: SVGElement, i: number, count: number): Animation | null {
  const stagger = Math.min(i * (420 / Math.max(count, 1)), 420);
  switch (kindOf(m)) {
    case "bar":
      return m.animate([{ transform: "scaleY(0)" }, { transform: "scaleY(1)" }], ease(650, stagger));
    case "line":
      return m.animate([{ strokeDasharray: "1 1", strokeDashoffset: 1 }, { strokeDasharray: "1 1", strokeDashoffset: 0 }], ease(900, 0));
    case "area":
      return m.animate([{ opacity: 0, transform: "scaleY(0)" }, { opacity: 1, transform: "scaleY(1)" }], ease(800, 0));
    case "dot":
      return m.animate([{ opacity: 0 }, { opacity: 1 }], ease(300, 500 + stagger));
    case "slice": {
      const share = Number((m.getAttribute("stroke-dasharray") ?? "0").split(" ")[0]);
      const start = -Number(m.getAttribute("stroke-dashoffset") ?? "0");
      return m.animate([{ strokeDasharray: "0 100" }, { strokeDasharray: `${share} 100` }], { ...ease(Math.max(share * 9, 120), start * 9), easing: "linear" });
    }
    default:
      return null;
  }
}

/** Draws the chart in `fig` from nothing, now. */
export function drawIn(fig: HTMLElement): void {
  for (const a of fig.getAnimations({ subtree: true })) a.cancel();
  if (still()) {
    fig.dataset["chart"] = "drawn";
    return;
  }
  fig.dataset["chart"] = "drawing";
  const list = marks(fig);
  const runs = list.map((m, i) => growIn(m, i, list.length)).filter((a): a is Animation => a !== null);
  for (const g of fig.querySelectorAll(".mdx-chart-grid, .mdx-chart-labels")) runs.push(g.animate([{ opacity: 0 }, { opacity: 1 }], ease(400, 0)));
  settle(fig, runs);
}

/** One mark moved from how it was (`b`) to how it is. */
function tween(b: Shape, m: SVGElement): Animation | null {
  const now = shapeOf(m);
  if (b.kind !== now.kind) return null;
  const run = ease(600, 0);
  switch (now.kind) {
    case "bar":
    case "neg":
      if (now.size <= 0) return null;
      return m.animate([{ transform: `translateY(${b.edge - now.edge}px) scaleY(${b.size / now.size})` }, { transform: "none" }], run);
    case "dot":
      return m.animate([{ transform: `translateY(${b.edge - now.edge}px)` }, { transform: "none" }], run);
    case "line":
    case "area":
      return b.path === now.path ? null : m.animate([{ d: `path("${b.path}")` }, { d: `path("${now.path}")` }], run);
    case "slice":
      return m.animate([{ strokeDasharray: b.dash, strokeDashoffset: b.offset }, { strokeDasharray: now.dash, strokeDashoffset: now.offset }], run);
    default:
      return null;
  }
}

/** Puts `next` in place of `fig`'s drawing and moves each mark from its
 * old value to its new one. A chart that changed shape (another kind,
 * more or fewer marks) is drawn in afresh instead. */
export function morph(fig: HTMLElement, next: SVGSVGElement | null): void {
  const old = fig.querySelector<SVGSVGElement>("svg.mdx-chart-plot");
  const before = marks(old).map(shapeOf);
  if (old !== null && next !== null) old.replaceWith(next);
  else if (next !== null) fig.prepend(next);
  else old?.remove();
  const after = marks(next);
  const state = fig.dataset["chart"];
  if (next === null || state === undefined || state === "waiting") return;
  if (still()) {
    fig.dataset["chart"] = "drawn";
    return;
  }
  if (before.length !== after.length || before.some((b, i) => b.kind !== shapeOf(after[i]!).kind)) {
    drawIn(fig);
    return;
  }
  fig.dataset["chart"] = "moving";
  const runs = after.map((m, i) => tween(before[i]!, m)).filter((a): a is Animation => a !== null);
  settle(fig, runs);
}

/** Draws in each chart in `root` (or `root` itself) as it comes on screen. With `again`
 * (a slide), a chart that left the screen draws in again when it comes
 * back. Gives back what stops watching. */
export function watchCharts(root: ParentNode, again = false): () => void {
  const self = root instanceof HTMLElement && root.matches("figure.mdx-chart") ? [root] : [];
  const figs = [...self, ...root.querySelectorAll<HTMLElement>("figure.mdx-chart")].filter((f) => f.querySelector("svg.mdx-chart-plot") !== null);
  if (typeof IntersectionObserver === "undefined" || still()) {
    for (const f of figs) f.dataset["chart"] = "drawn";
    return () => {};
  }
  // A slide may be in the presentation's other window, which has its own.
  const view = (figs[0]?.ownerDocument.defaultView ?? window) as Window & typeof globalThis;
  const seen = new view.IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        const fig = e.target as HTMLElement;
        if (e.isIntersecting && fig.dataset["chart"] === "waiting") drawIn(fig);
        else if (!e.isIntersecting && again && fig.dataset["chart"] === "drawn") fig.dataset["chart"] = "waiting";
      }
    },
    { threshold: 0.2 },
  );
  for (const f of figs) {
    f.dataset["chart"] = "waiting";
    seen.observe(f);
  }
  return () => seen.disconnect();
}
