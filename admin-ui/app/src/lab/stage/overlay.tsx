/* What is drawn over the cards, at screen size whatever the zoom: the
 * outline of each picked card, the eight resize handles and the size of one
 * picked card, the four dots an arrow is drawn from, the snapping guides,
 * the selection rectangle and the arrow being drawn. */

import type { CardNode, Side } from "../core";
import type { Overlay } from "./drags";
import { sidePoint } from "./gestures";

/** The eight handles, by compass point. */
function grips(n: CardNode): { name: string; x: number; y: number }[] {
  const xs = { w: n.x, m: n.x + n.width / 2, e: n.x + n.width };
  const ys = { n: n.y, m: n.y + n.height / 2, s: n.y + n.height };
  return [
    { name: "nw", x: xs.w, y: ys.n },
    { name: "n", x: xs.m, y: ys.n },
    { name: "ne", x: xs.e, y: ys.n },
    { name: "e", x: xs.e, y: ys.m },
    { name: "se", x: xs.e, y: ys.s },
    { name: "s", x: xs.m, y: ys.s },
    { name: "sw", x: xs.w, y: ys.s },
    { name: "w", x: xs.w, y: ys.m },
  ];
}

export function SelectionOverlay({
  k,
  picked,
  single,
  handles,
  overlay,
  dragging,
}: {
  k: number;
  picked: CardNode[];
  single: CardNode | undefined;
  handles: CardNode[];
  overlay: Overlay;
  dragging: boolean;
}) {
  const px = (v: number) => v / k;
  const sides: Side[] = ["top", "right", "bottom", "left"];
  return (
    <g>
      {picked.map((n) => (
        <rect key={n.id} x={n.x} y={n.y} width={n.width} height={n.height} className="dg-sel-box" strokeWidth={px(1.5)} />
      ))}
      {picked.length > 1 && !dragging && <SelectionBox nodes={picked} k={k} />}
      {single && (
        <g>
          {grips(single).map((g) => (
            <rect
              key={g.name}
              data-resize={g.name}
              data-of={single.id}
              className={"dg-resize " + g.name}
              x={g.x - px(4)}
              y={g.y - px(4)}
              width={px(8)}
              height={px(8)}
              strokeWidth={px(1.5)}
            />
          ))}
          <g transform={`translate(${single.x + single.width / 2} ${single.y + single.height + px(26)}) scale(${px(1)})`} pointerEvents="none">
            <rect x={-38} y={0} width={76} height={20} rx={4} className="dg-size-tag" />
            <text x={0} y={14} textAnchor="middle" className="dg-size-text" data-testid="size-tag">
              {Math.round(single.width)} × {Math.round(single.height)}
            </text>
          </g>
        </g>
      )}
      {!dragging &&
        handles.map((n) =>
          sides.map((side) => {
            const p = sidePoint(n, side);
            const out = { top: [0, -14], right: [14, 0], bottom: [0, 14], left: [-14, 0] }[side];
            return <circle key={n.id + side} data-handle={side} data-of={n.id} cx={p.x + px(out[0]!)} cy={p.y + px(out[1]!)} r={px(5)} className="dg-handle" strokeWidth={px(1.5)} />;
          }),
        )}
      {overlay.guides.map((g, i) =>
        g.axis === "x" ? (
          <line key={i} x1={g.at} x2={g.at} y1={g.from - px(8)} y2={g.to + px(8)} className="dg-guide" strokeWidth={px(1)} />
        ) : (
          <line key={i} y1={g.at} y2={g.at} x1={g.from - px(8)} x2={g.to + px(8)} className="dg-guide" strokeWidth={px(1)} />
        ),
      )}
      {overlay.wire && <path d={`M${overlay.wire.x1} ${overlay.wire.y1}L${overlay.wire.x2} ${overlay.wire.y2}`} className="dg-wire" strokeWidth={px(1.5)} />}
      {overlay.marquee && (
        <rect x={overlay.marquee.x} y={overlay.marquee.y} width={overlay.marquee.width} height={overlay.marquee.height} className="dg-marquee" strokeWidth={px(1)} />
      )}
    </g>
  );
}

/** The box round several picked cards. */
function SelectionBox({ nodes, k }: { nodes: CardNode[]; k: number }) {
  const x = Math.min(...nodes.map((n) => n.x));
  const y = Math.min(...nodes.map((n) => n.y));
  const w = Math.max(...nodes.map((n) => n.x + n.width)) - x;
  const h = Math.max(...nodes.map((n) => n.y + n.height)) - y;
  const pad = 6 / k;
  return <rect x={x - pad} y={y - pad} width={w + pad * 2} height={h + pad * 2} className="dg-sel-group" strokeWidth={1 / k} />;
}
