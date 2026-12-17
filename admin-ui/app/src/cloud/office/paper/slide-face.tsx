/* One slide as losos-mdx drew it. The one shown full screen while
 * presenting draws its charts in each time it appears (chart-motion);
 * the strip's and the next slide's pictures stay still. */

import * as React from "react";
import { cn } from "@/lib/utils";
import { watchCharts } from "@/mdx/chart-motion";
import type { SlideShown } from "./present";

export function SlideFace({ slide, className, moving = false }: { slide: SlideShown; className?: string; moving?: boolean }) {
  const ref = React.useRef<HTMLDivElement>(null);
  React.useEffect(() => {
    const el = ref.current;
    if (!moving || el === null) return;
    return watchCharts(el, true);
  }, [moving, slide.html]);
  return (
    <div
      ref={ref}
      className={cn("paper-show mdx-document", `paper-slide-${slide.layout}`, className)}
      // losos-mdx's output: sanitized by its allowlist, nothing runs.
      dangerouslySetInnerHTML={{ __html: slide.html }}
    />
  );
}
