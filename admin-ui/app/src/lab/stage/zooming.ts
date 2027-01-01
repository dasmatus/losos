/* What moves and zooms the canvas besides a press: the wheel pans it, and
 * the wheel with Ctrl or ⌘ zooms it round the pointer. Every browser but
 * Safari reports two fingers on a touchpad as that wheel with Ctrl; Safari
 * has gesture events of its own for them. */

import * as React from "react";
import { store } from "../store";

/** Safari's event for two fingers, which the DOM's own types leave out. */
export interface FingersEvent extends UIEvent {
  readonly scale: number;
  readonly clientX: number;
  readonly clientY: number;
}

/** `touched` says whether fingers are on the screen: gestures.ts zooms for
 * those, and an iPhone reports them here as well. */
export function useZooming(svg: React.RefObject<SVGSVGElement | null>, touched: () => boolean): void {
  React.useEffect(() => {
    const el = svg.current;
    if (!el) return;
    const zoomAt = (at: { clientX: number; clientY: number }, factor: number) => {
      const r = el.getBoundingClientRect();
      store().camera.zoomAt(at.clientX - r.left, at.clientY - r.top, factor);
    };
    const wheel = (ev: WheelEvent) => {
      const zooms = ev.ctrlKey || ev.metaKey;
      // The words being typed scroll in their own box, but zoom with the rest.
      if (!zooms && (ev.target as Element).closest?.(".dg-editor")) return;
      ev.preventDefault();
      if (zooms) return zoomAt(ev, Math.exp(-ev.deltaY * (ev.deltaMode ? 0.05 : 0.01)));
      const k = ev.deltaMode ? 16 : 1;
      store().camera.pan(-(ev.shiftKey ? ev.deltaY : ev.deltaX) * k, -(ev.shiftKey ? 0 : ev.deltaY) * k);
    };
    let scale = 1;
    const spread = (event: Event) => {
      const ev = event as FingersEvent;
      if (ev.type === "gesturechange" && !touched()) zoomAt(ev, ev.scale / scale);
      scale = ev.scale;
    };
    el.addEventListener("wheel", wheel, { passive: false });
    el.addEventListener("gesturestart", spread);
    el.addEventListener("gesturechange", spread);
    return () => {
      el.removeEventListener("wheel", wheel);
      el.removeEventListener("gesturestart", spread);
      el.removeEventListener("gesturechange", spread);
    };
  }, [svg, touched]);
}
