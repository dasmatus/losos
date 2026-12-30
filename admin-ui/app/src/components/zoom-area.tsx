import * as React from "react";
import { Pinch, type Point } from "@/lib/pinch";
import { cn } from "@/lib/utils";

/** A frame whose picture is pinched, moved and double-tapped on its own. The
 * page around it keeps its size, which the LosOS app on an iPhone locks. */
export function ZoomArea({ className, children }: { className?: string; children: React.ReactNode }) {
  const frame = React.useRef<HTMLDivElement>(null);
  const held = React.useRef<HTMLDivElement>(null);

  React.useEffect(() => {
    const [outer, inner] = [frame.current, held.current];
    if (outer === null || inner === null) return;
    const pinch = new Pinch();
    const from = (touch: Touch): Point => {
      const box = outer.getBoundingClientRect();
      return { x: touch.clientX - box.left, y: touch.clientY - box.top };
    };
    const size = () => ({ width: outer.clientWidth, height: outer.clientHeight });
    const draw = () => {
      const { scale, x, y } = pinch.placed;
      inner.style.transform = pinch.enlarged ? `translate(${x}px, ${y}px) scale(${scale})` : "";
    };
    const hold = (event: TouchEvent) => pinch.hold([...event.targetTouches].map(from));
    const move = (event: TouchEvent) => {
      if (!pinch.move([...event.targetTouches].map(from), size())) return;
      event.preventDefault();
      draw();
    };
    const release = (event: TouchEvent) => {
      const last = event.changedTouches[0];
      if (event.targetTouches.length > 0 || last === undefined) return hold(event);
      if (!pinch.release(from(last), event.timeStamp, size())) return;
      event.preventDefault();
      draw();
    };
    // React listens for touches without a say in the page's own scrolling.
    outer.addEventListener("touchstart", hold, { passive: true });
    outer.addEventListener("touchmove", move, { passive: false });
    outer.addEventListener("touchend", release, { passive: false });
    outer.addEventListener("touchcancel", hold);
    return () => {
      outer.removeEventListener("touchstart", hold);
      outer.removeEventListener("touchmove", move);
      outer.removeEventListener("touchend", release);
      outer.removeEventListener("touchcancel", hold);
    };
  }, []);

  return (
    <div ref={frame} className={cn("overflow-hidden", className)} data-zoom-area>
      <div ref={held} className="relative origin-top-left">
        {children}
      </div>
    </div>
  );
}
