/* A card on the canvas: its outline (shapes.ts) and, in a foreignObject,
 * its words, device, machine, link or file; and a group, a labelled frame
 * other cards sit in. Nothing here writes a style attribute: positions are
 * SVG attributes, colours a custom property through React's style prop. */

import type * as React from "react";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { colorValue } from "../canvas/colors";
import { machineOf } from "../canvas/machines";
import { firstLine } from "../canvas/markdown";
import { Markdown } from "../canvas/md-view";
import { centred, outline, textBox } from "../canvas/shapes";
import type { CardNode } from "../core";
import { deviceOf } from "../devices";
import { ops } from "../ops";
import type { DiagramStore } from "../store";
import { DeviceBody, FileBody, LinkBody, MachineBody } from "./bodies";
import { LineEditor, TextEditor } from "./editor";

function tint(color: string | undefined): React.CSSProperties | undefined {
  const c = colorValue(color);
  return c ? ({ "--dg-card": c } as React.CSSProperties) : undefined;
}

function finishCard(n: CardNode, text: string): void {
  const o = ops().cards;
  if (n.type === "link") o.update(n.id, { url: text.trim() });
  else if (text !== (n.text ?? "")) o.update(n.id, { text });
  o.stopEditing();
}

function Body({ n, s, editing }: { n: CardNode; s: DiagramStore; editing: boolean }) {
  const t = useT();
  const device = deviceOf(n.losos);
  if (editing && n.type === "link") return <LineEditor initial={n.url ?? ""} label={t("dg.edit.url")} onDone={(v) => finishCard(n, v)} />;
  if (editing) return <TextEditor initial={n.text ?? ""} onDone={(v) => finishCard(n, v)} />;
  if (device) return <DeviceBody n={n} kind={device} />;
  if (machineOf(n.losos)) return <MachineBody n={n} s={s} />;
  if (n.type === "link") return <LinkBody n={n} />;
  if (n.type === "file") return <FileBody n={n} cloud={s.cloud} />;
  return <Markdown text={n.text ?? ""} />;
}

export function Card({ n, s, selected, editing }: { n: CardNode; s: DiagramStore; selected: boolean; editing: boolean }) {
  const t = useT();
  const shape = n.type === "text" ? n.styleAttributes?.["shape"] : undefined;
  const o = outline(shape, n.width, n.height);
  const box = textBox(shape, n.width, n.height);
  const border = n.styleAttributes?.["border"];
  const align = n.styleAttributes?.["textAlign"];
  const device = deviceOf(n.losos);
  const label = n.type === "link" ? (n.url ?? "") : n.type === "file" ? (n.file ?? "") : firstLine(n.text ?? "") || t("dg.card.empty");
  return (
    <g
      className={cn("dg-node", "kind-" + n.type, n.color && "colored", selected && "sel", border && "border-" + border, device && "device")}
      data-node={n.id}
      transform={`translate(${n.x} ${n.y})`}
      style={tint(n.color)}
      role="button"
      tabIndex={-1}
      aria-label={label}
      aria-pressed={selected}
    >
      <path d={o.d} className="dg-shape" />
      {o.inner && <path d={o.inner} className="dg-shape-inner" />}
      <foreignObject x={box.x} y={box.y} width={Math.max(1, box.w)} height={Math.max(1, box.h)}>
        <div className={cn("dg-body", centred(shape) && "centred", align && "align-" + align, device && "device")} data-node-body={n.id}>
          <Body n={n} s={s} editing={editing} />
        </div>
      </foreignObject>
    </g>
  );
}

export function Group({ n, selected, editing }: { n: CardNode; selected: boolean; editing: boolean }) {
  const t = useT();
  return (
    <g
      className={cn("dg-group", n.color && "colored", selected && "sel")}
      data-node={n.id}
      transform={`translate(${n.x} ${n.y})`}
      style={tint(n.color)}
      role="group"
      aria-label={n.label || t("dg.card.group")}
    >
      <rect width={n.width} height={n.height} rx={10} className="dg-group-box" />
      {editing ? (
        <foreignObject x={0} y={-32} width={Math.max(160, n.width)} height={28}>
          <LineEditor
            initial={n.label ?? ""}
            label={t("dg.edit.groupLabel")}
            onDone={(label) => {
              ops().cards.update(n.id, { label });
              ops().cards.stopEditing();
            }}
          />
        </foreignObject>
      ) : (
        <text x={2} y={-9} className="dg-group-label" data-group-label={n.id}>
          {n.label || t("dg.card.group")}
        </text>
      )}
    </g>
  );
}
