/* Small SVG helpers every part of the tour draws with: an icon placed in
 * the picture, an id that url(#…) can name, and the mesh's hatch. Kept
 * apart from the miniature page (mini-page.tsx) so the sidebar, the frame
 * and the scenes can all use them without importing one another. */

import * as React from "react";
import { KeylineIcon, type IconComponent } from "@/lib/icon";

/** An SVG-safe id: useId's output can carry characters url(#…) does not take. */
export function useSvgId(prefix: string): string {
  return `${prefix}-${React.useId().replace(/[^a-zA-Z0-9_-]/g, "")}`;
}

/** An icon placed inside an SVG, as a nested <svg>. */
export function Glyph({
  icon,
  x,
  y,
  size,
  className,
}: {
  icon: IconComponent;
  x: number;
  y: number;
  size: number;
  className?: string;
}) {
  return (
    <KeylineIcon
      icon={icon}
      x={x}
      y={y}
      size={size}
      strokeWidth={1.5}
      color="currentColor"
      className={className}
      aria-hidden="true"
    />
  );
}

/** The hatch the real UI draws for "on the mesh": the accent with light stripes. */
export function Hatch({ id }: { id: string }) {
  return (
    <pattern id={id} width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
      <rect width="5" height="5" className="fill-accent" />
      <rect width="1.6" height="5" className="fill-white" opacity="0.32" />
    </pattern>
  );
}
