/* A QR code of an invitation link, drawn as one SVG path. */

import * as React from "react";
import encodeQR from "qr";

export function QrCode({ text, label }: { text: string; label: string }) {
  const d = React.useMemo(() => {
    const grid = encodeQR(text, "raw", { ecc: "medium", border: 2 });
    const parts: string[] = [];
    grid.forEach((row, y) =>
      row.forEach((dark, x) => {
        if (dark) parts.push(`M${x} ${y}h1v1h-1z`);
      }),
    );
    return { path: parts.join(""), size: grid.length };
  }, [text]);
  return (
    <svg role="img" aria-label={label} data-private="" viewBox={`0 0 ${d.size} ${d.size}`} className="size-44 shrink-0 rounded-md bg-white" shapeRendering="crispEdges">
      <path d={d.path} fill="#000" />
    </svg>
  );
}
