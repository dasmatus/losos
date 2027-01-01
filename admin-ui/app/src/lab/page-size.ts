/* Two fingers on the Diagrams page zoom the diagram and nothing else: the
 * page, its panels and its bars keep their size. What the canvas does with
 * the same fingers is stage/zooming.ts and stage/fingers.ts. */

import * as React from "react";

/** Browsers enlarge a page for a wheel with Ctrl (two fingers on a
 * touchpad), for two fingers on the screen, and in Safari for its own
 * gesture events. Ctrl and + still enlarge it. */
export function useFixedPageSize(): void {
  React.useEffect(() => {
    const root = document.documentElement;
    const keep = (ev: Event) => {
      if (ev.cancelable) ev.preventDefault();
    };
    const wheel = (ev: WheelEvent) => ev.ctrlKey && keep(ev);
    const touch = (ev: TouchEvent) => ev.touches.length > 1 && keep(ev);
    const always = { capture: true, passive: false };
    root.classList.add("dg-fixed-size");
    window.addEventListener("wheel", wheel, always);
    window.addEventListener("touchstart", touch, always);
    window.addEventListener("touchmove", touch, always);
    window.addEventListener("gesturestart", keep, always);
    window.addEventListener("gesturechange", keep, always);
    return () => {
      root.classList.remove("dg-fixed-size");
      window.removeEventListener("wheel", wheel, always);
      window.removeEventListener("touchstart", touch, always);
      window.removeEventListener("touchmove", touch, always);
      window.removeEventListener("gesturestart", keep, always);
      window.removeEventListener("gesturechange", keep, always);
    };
  }, []);
}
