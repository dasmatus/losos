/* The canvas: groups under arrows under cards, then the selection and the
 * other people's pointers, on a dotted ground that fades out when zoomed
 * far out. The wheel pans and Ctrl or ⌘ with it (or a pinch) zooms round
 * the pointer. The gestures are gestures.ts, the keys keys.ts. */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { CardNode } from "../core";
import { PeerLayer } from "../live/cursors";
import { live } from "../live/session";
import { store, useDiagram } from "../store";
import { Arrow } from "./arrow";
import { Card, Group } from "./card";
import type { Overlay } from "./drags";
import { Gestures } from "./gestures";
import { hovered } from "./hover";
import { useCanvasKeys } from "./keys";
import { SelectionOverlay } from "./overlay";
import { SelectionBar } from "./quick";

function useWheel(svg: React.RefObject<SVGSVGElement | null>): void {
  React.useEffect(() => {
    const el = svg.current;
    if (!el) return;
    const onWheel = (ev: WheelEvent) => {
      if ((ev.target as Element).closest?.(".dg-editor")) return;
      ev.preventDefault();
      const cam = store().camera;
      if (ev.ctrlKey || ev.metaKey) {
        const r = el.getBoundingClientRect();
        cam.zoomAt(ev.clientX - r.left, ev.clientY - r.top, Math.exp(-ev.deltaY * (ev.deltaMode ? 0.05 : 0.01)));
      } else {
        const k = ev.deltaMode ? 16 : 1;
        cam.pan(-(ev.shiftKey ? ev.deltaY : ev.deltaX) * k, -(ev.shiftKey ? 0 : ev.deltaY) * k);
      }
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => el.removeEventListener("wheel", onWheel);
  }, [svg]);
}

function useSize(wrap: React.RefObject<HTMLDivElement | null>): void {
  React.useEffect(() => {
    const el = wrap.current;
    if (!el) return;
    let fitted = false;
    const ro = new ResizeObserver(() => {
      const r = el.getBoundingClientRect();
      const s = store();
      s.camera.width = r.width;
      s.camera.height = r.height;
      if (!fitted && r.width) {
        fitted = true;
        s.fit();
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, [wrap]);
}

export function Stage() {
  const s = useDiagram();
  useDiagram("cam");
  const t = useT();
  const wrap = React.useRef<HTMLDivElement>(null);
  const svg = React.useRef<SVGSVGElement>(null);
  const [overlay, setOverlay] = React.useState<Overlay>({ marquee: null, wire: null, guides: [] });
  const [hover, setHover] = React.useState<string | null>(null);
  const [space, setSpace] = React.useState(false);
  const g = React.useMemo(() => new Gestures(store(), () => svg.current, (o) => setOverlay((p) => ({ ...p, ...o }))), []);
  const onSpace = React.useCallback(
    (down: boolean) => {
      g.space = down;
      setSpace(down);
    },
    [g],
  );
  useCanvasKeys(onSpace);
  useWheel(svg);
  useSize(wrap);

  const cam = s.cam;
  const { nodes, edges } = s.snap;
  const sel = s.ui.sel;
  const editing = s.ui.editing;
  const picked = nodes.filter((n) => sel.nodes.includes(n.id));
  const single = picked.length === 1 && sel.edges.length === 0 && editing === null ? picked[0] : undefined;
  const handles = [...new Set([hover, single?.id])]
    .map((id) => (id ? s.node(id) : undefined))
    .filter((n): n is CardNode => !!n && n.type !== "group" && editing?.id !== n.id);
  const dragging = g.drag !== null && g.drag.kind !== "pan";
  const cursor = s.ui.arm ? "place" : s.ui.tool === "hand" || space ? "hand" : "select";
  const ground = Math.max(0, Math.min(1, (cam.k - 0.3) / 0.3));
  return (
    <div ref={wrap} className="relative h-full min-h-0 overflow-hidden" data-testid="diagram-wrap">
      <svg
        ref={svg}
        className={cn("dg-canvas", "tool-" + cursor)}
        aria-label={t("dg.canvas.label")}
        tabIndex={0}
        data-testid="diagram"
        onPointerDown={(e) => {
          // A press inside the words being typed leaves the editor its focus.
          if (!(e.target as Element).closest(".dg-editor")) svg.current?.focus({ preventScroll: true });
          g.down(e.nativeEvent);
        }}
        onPointerMove={(e) => {
          g.move(e.nativeEvent);
          if (g.drag) return;
          const target = e.target as Element;
          const p = g.toCanvas(e.nativeEvent);
          setHover((last) => hovered(store(), target, p, last));
        }}
        onPointerUp={(e) => g.up(e.nativeEvent)}
        onPointerCancel={(e) => g.up(e.nativeEvent)}
        onPointerLeave={() => {
          live()?.point(null);
          if (!g.drag) setHover(null);
        }}
        onDoubleClick={(e) => g.double(e.nativeEvent)}
        onContextMenu={(e) => e.preventDefault()}
      >
        <defs>
          <pattern id="dg-dots" width={24} height={24} patternUnits="userSpaceOnUse" patternTransform={`translate(${cam.x} ${cam.y}) scale(${cam.k})`}>
            <circle cx={1} cy={1} r={1 / Math.max(cam.k, 0.5)} className="dg-dot" />
          </pattern>
        </defs>
        {ground > 0 && <rect width="100%" height="100%" fill="url(#dg-dots)" opacity={ground} />}
        <g transform={`translate(${cam.x} ${cam.y}) scale(${cam.k})`}>
          {nodes
            .filter((n) => n.type === "group")
            .map((n) => (
              <Group key={n.id} n={n} selected={sel.nodes.includes(n.id)} editing={editing?.id === n.id} />
            ))}
          {edges.map((e) => (
            <Arrow key={e.id} e={e} selected={sel.edges.includes(e.id)} editing={editing?.id === e.id} />
          ))}
          {nodes
            .filter((n) => n.type !== "group")
            .map((n) => (
              <Card key={n.id} n={n} s={s} selected={sel.nodes.includes(n.id)} editing={editing?.id === n.id} />
            ))}
          <SelectionOverlay k={cam.k} picked={picked} single={single} handles={handles} overlay={overlay} dragging={dragging} />
          <PeerLayer k={cam.k} />
        </g>
      </svg>
      <SelectionBar svg={svg} busy={dragging || overlay.marquee !== null || overlay.wire !== null} />
    </div>
  );
}
