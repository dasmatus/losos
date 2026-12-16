/* An arrow between two cards: the path the core routed, a wide invisible
 * stroke to pick it by, its heads and its label. */

import type * as React from "react";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { colorValue } from "../canvas/colors";
import { dash, head } from "../canvas/shapes";
import type { ArrowEdge } from "../core";
import { ops } from "../ops";
import { LineEditor } from "./editor";

export function Arrow({ e, selected, editing }: { e: ArrowEdge; selected: boolean; editing: boolean }) {
  const t = useT();
  const color = colorValue(e.color);
  const style = color ? ({ "--dg-edge": color } as React.CSSProperties) : undefined;
  const tip = head(e.styleAttributes?.["arrow"]);
  const [lx, ly] = e.labelAt;
  return (
    <g className={cn("dg-edge", color && "colored", selected && "sel")} data-edge={e.id} style={style}>
      <path d={e.path} className="dg-edge-hit" />
      <path d={e.path} className="dg-edge-line" strokeDasharray={dash(e.styleAttributes?.["path"])} />
      {e.heads.map((h) => (
        <path key={h.end} d={tip.d} className={tip.fill ? "dg-head" : "dg-head open"} transform={`translate(${h.x} ${h.y}) rotate(${h.angle})`} />
      ))}
      {editing ? (
        <foreignObject x={lx - 90} y={ly - 15} width={180} height={30}>
          <LineEditor
            initial={e.label ?? ""}
            label={t("dg.edit.edgeLabel")}
            centred
            onDone={(label) => {
              ops().cards.updateArrow(e.id, { label });
              ops().cards.stopEditing();
            }}
          />
        </foreignObject>
      ) : (
        e.label && (
          <text x={lx} y={ly} className="dg-edge-label" textAnchor="middle" dominantBaseline="middle">
            {e.label}
          </text>
        )
      )}
    </g>
  );
}
