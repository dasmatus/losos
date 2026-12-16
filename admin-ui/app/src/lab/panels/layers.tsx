/* The layers panel on the left, as in Figma: every card, the top one
 * first, with the cards inside a group under it. A click picks one, Shift
 * or Ctrl adds it, a double click types into it. */

import { useT } from "@/lib/i18n-react";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { File, Frame, Link, Monitor, Type } from "@keyline-icons/react";
import { machineOf } from "../canvas/machines";
import { firstLine } from "../canvas/markdown";
import type { CardNode } from "../core";
import { deviceOf } from "../devices";
import { ops } from "../ops";
import { store, useDiagram } from "../store";

function within(n: CardNode, g: CardNode): boolean {
  return n.id !== g.id && n.x >= g.x && n.y >= g.y && n.x + n.width <= g.x + g.width && n.y + n.height <= g.y + g.height;
}

function iconOf(n: CardNode): IconComponent {
  const device = deviceOf(n.losos);
  if (device) return device.icon;
  if (machineOf(n.losos)) return Monitor;
  return n.type === "group" ? Frame : n.type === "link" ? Link : n.type === "file" ? File : Type;
}

export function nameOf(n: CardNode): string {
  if (n.type === "group") return n.label ?? "";
  if (n.type === "link") return n.url ?? "";
  if (n.type === "file") return (n.file ?? "").split("/").pop() ?? "";
  return firstLine(n.text ?? "");
}

function Row({ n, depth, picked }: { n: CardNode; depth: number; picked: boolean }) {
  const t = useT();
  return (
    <li>
      <button
        type="button"
        className={cn(
          "flex h-7 w-full items-center gap-2 rounded-md pr-2 text-left text-[12.5px] text-ink hover:bg-sunk",
          picked && "bg-accent-wash text-accent hover:bg-accent-wash",
        )}
        style={{ paddingLeft: `${8 + depth * 14}px` }}
        aria-pressed={picked}
        data-layer={n.id}
        onClick={(e) => {
          const sel = store().ui.sel;
          const add = e.shiftKey || e.metaKey || e.ctrlKey;
          const nodes = add ? (picked ? sel.nodes.filter((x) => x !== n.id) : [...sel.nodes, n.id]) : [n.id];
          ops().cards.select({ nodes, edges: add ? sel.edges : [] });
        }}
        onDoubleClick={() => ops().cards.edit("node", n.id)}
      >
        <KeylineIcon icon={iconOf(n)} size={14} className="shrink-0" />
        <span className="truncate">{nameOf(n) || t(n.type === "group" ? "dg.card.group" : "dg.card.empty")}</span>
      </button>
    </li>
  );
}

export function Layers() {
  const s = useDiagram();
  const t = useT();
  const nodes = s.snap.nodes;
  const groups = nodes.filter((n) => n.type === "group");
  const inGroup = new Map<string, string>();
  for (const g of [...groups].sort((a, b) => b.width * b.height - a.width * a.height)) {
    for (const n of nodes) if (within(n, g)) inGroup.set(n.id, g.id);
  }
  const rows: { n: CardNode; depth: number }[] = [];
  const walk = (parent: string | undefined, depth: number) => {
    for (const n of [...nodes].reverse()) {
      if (inGroup.get(n.id) !== parent) continue;
      rows.push({ n, depth });
      if (n.type === "group") walk(n.id, depth + 1);
    }
  };
  walk(undefined, 0);
  return (
    <nav aria-label={t("dg.layers.title")} className="flex min-h-0 flex-1 flex-col" data-testid="layers">
      <h2 className="px-3 pt-3 pb-1.5 text-[12px] font-semibold text-ink">{t("dg.layers.title")}</h2>
      <ul className="min-h-0 flex-1 overflow-y-auto px-1.5 pb-2">
        {rows.map(({ n, depth }) => (
          <Row key={n.id} n={n} depth={depth} picked={s.ui.sel.nodes.includes(n.id)} />
        ))}
      </ul>
    </nav>
  );
}
