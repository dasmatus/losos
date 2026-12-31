/* The bar over the selection (components/quick-actions.tsx draws it): the
 * colour, an arrow's direction, typing, an arrow between two cards,
 * grouping, a copy, the bin and the box's AI, above the cards and clear of
 * their dots. Each button is an operation the canvas already has, so one
 * undo takes it back. It hides during a drag and while a card is typed
 * into. Other parts add to "diagram.selection". */

import type * as React from "react";
import { QuickActions } from "@/components/quick-actions";
import { useT } from "@/lib/i18n-react";
import { quickActionsFor, type QuickSection } from "@/lib/quick-actions";
import { ArrowLeftRight, ArrowRight, Copy, Delete, Group, Palette, Pen } from "@keyline-icons/react";
import { Colors, colorValue } from "../canvas/colors";
import { directionOf, directionPatch, directions, shared } from "../canvas/directions";
import type { ArrowEdge, CardNode, Rect, Side } from "../core";
import { ops } from "../ops";
import { colorNames } from "../panels/swatches";
import { type DiagramStore, useDiagram } from "../store";
import { box } from "./drags";

declare module "@/lib/quick-actions" {
  interface QuickSubjects {
    /** Cards and arrows picked in a diagram. */
    "diagram.selection": { nodes: readonly CardNode[]; edges: readonly ArrowEdge[] };
  }
}

/** The sides two cards face each other on, for an arrow between them. */
export function facing(a: Rect, b: Rect): [Side, Side] {
  const dx = b.x + b.width / 2 - (a.x + a.width / 2);
  const dy = b.y + b.height / 2 - (a.y + a.height / 2);
  if (Math.abs(dx) >= Math.abs(dy)) return dx >= 0 ? ["right", "left"] : ["left", "right"];
  return dy >= 0 ? ["bottom", "top"] : ["top", "bottom"];
}

/** Screen points the bar keeps clear of the cards, past what is drawn round
 *  them (overlay.tsx): the arrow dots, and under one card its size. A
 *  group's name stands above its frame and grows with the zoom. */
enum Clear {
  Dots = 20,
  Size = 46,
  Name = 24,
}

/** The box with room for the dots, the size and a group's name. */
function clearOf(rect: DOMRect, nodes: readonly CardNode[], zoom: number): DOMRect {
  const above = nodes.some((n) => n.type === "group") ? Math.max(Clear.Dots, Clear.Name * zoom) : Clear.Dots;
  const below = nodes.length === 1 ? Clear.Size : Clear.Dots;
  return DOMRect.fromRect({ x: rect.x, y: rect.y - above, width: rect.width, height: rect.height + above + below });
}

/** The selection's box on the screen, or null when it is off the canvas. */
function anchorOf(s: DiagramStore, el: SVGSVGElement | null, rects: Rect[]): DOMRect | null {
  if (!el || rects.length === 0) return null;
  const b = box(rects);
  const r = el.getBoundingClientRect();
  const c = s.cam;
  const left = Math.max(r.left, r.left + c.x + b.x * c.k);
  const top = Math.max(r.top, r.top + c.y + b.y * c.k);
  const right = Math.min(r.right, r.left + c.x + (b.x + b.width) * c.k);
  const bottom = Math.min(r.bottom, r.top + c.y + (b.y + b.height) * c.k);
  return right > left && bottom > top ? DOMRect.fromRect({ x: left, y: top, width: right - left, height: bottom - top }) : null;
}

function words(n: CardNode): string {
  return [n.label, n.text, n.url, n.file].filter((x): x is string => typeof x === "string" && x.trim() !== "").join("\n");
}

export function SelectionBar({ svg, busy }: { svg: React.RefObject<SVGSVGElement | null>; busy: boolean }) {
  const s = useDiagram();
  useDiagram("cam");
  const t = useT();
  const sel = s.ui.sel;
  const nodes = s.snap.nodes.filter((n) => sel.nodes.includes(n.id));
  const edges = s.snap.edges.filter((e) => sel.edges.includes(e.id));
  const idle = !busy && s.ui.editing === null && s.ui.arm === null && s.ui.tool === "select";
  const ends = edges.flatMap((e) => [s.node(e.fromNode), s.node(e.toNode)]).filter((n): n is CardNode => n !== undefined);
  const drawn = idle ? anchorOf(s, svg.current, nodes.length > 0 ? nodes : ends) : null;
  const anchor = drawn && clearOf(drawn, nodes, s.cam.k);
  const ids = nodes.map((n) => n.id);
  const colors = new Set([...nodes.map((n) => n.color ?? ""), ...edges.map((e) => e.color ?? "")]);
  const one = nodes.length === 1 && edges.length === 0 ? nodes[0] : undefined;
  const pair = nodes.length === 2 && edges.length === 0 && nodes.every((n) => n.type !== "group") ? nodes : null;
  const names = colorNames();
  const sections: QuickSection[] = [
    [
      {
        kind: "choice",
        id: "color",
        label: t("quick.dg.color"),
        icon: Palette,
        value: colors.size === 1 ? [...colors][0]! : "mixed",
        options: [{ value: "", label: t("dg.color.none"), swatch: undefined }, ...Colors.presets.map((p, i) => ({ value: p, label: t(names[i]!), swatch: colorValue(p) }))],
        onChange: (value) => ops().cards.restyle(sel, { color: value || null }, { color: value || null }),
      },
      {
        kind: "choice",
        id: "direction",
        label: t("dg.style.ends"),
        icon: ArrowLeftRight,
        hidden: edges.length === 0,
        value: shared(edges, directionOf),
        options: directions().map((d) => ({ ...d, label: t(d.label) })),
        onChange: (value) => ops().cards.restyle({ nodes: [], edges: sel.edges }, {}, directionPatch(value)),
      },
      {
        id: "edit",
        label: t(one?.type === "group" ? "quick.dg.rename" : "quick.dg.edit"),
        icon: Pen,
        keys: ["Enter"],
        hidden: one === undefined || one.type === "file",
        onSelect: () => one !== undefined && ops().cards.edit("node", one.id),
      },
    ],
    [
      {
        id: "connect",
        label: t("quick.dg.connect"),
        icon: ArrowRight,
        hidden: pair === null,
        onSelect: () => {
          if (pair === null) return;
          const [from, to] = facing(pair[0]!, pair[1]!);
          ops().cards.connect(pair[0]!.id, from, pair[1]!.id, to);
        },
      },
      { id: "group", label: t("quick.dg.group"), icon: Group, keys: ["Mod", "G"], hidden: ids.length === 0 || one?.type === "group", onSelect: () => ops().arrange.group(ids) },
      { id: "duplicate", label: t("quick.dg.duplicate"), icon: Copy, keys: ["Mod", "D"], hidden: nodes.length === 0, onSelect: () => ops().arrange.duplicate() },
    ],
    quickActionsFor("diagram.selection", { nodes, edges }),
    [{ id: "delete", label: t("quick.dg.delete"), icon: Delete, keys: ["Delete"], danger: true, onSelect: () => ops().arrange.remove(sel) }],
  ];
  const text = nodes.map(words).filter((x) => x !== "");
  return (
    <QuickActions
      anchor={anchor}
      label={t("quick.diagram")}
      sections={sections}
      ask={text.length > 0 ? { context: "diagrams", sources: () => [{ title: s.snap.name || t("quick.diagram"), text: text.join("\n\n---\n\n") }] } : undefined}
      onReturn={() => svg.current?.focus({ preventScroll: true })}
      onDismiss={() => ops().cards.clear()}
      ceiling={() => svg.current?.getBoundingClientRect().top ?? 0}
    />
  );
}
