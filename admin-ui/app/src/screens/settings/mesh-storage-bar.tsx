import * as React from "react";

import { useT } from "@/lib/i18n-react";
import { setCssVar } from "@/lib/utils";
import { formatBytes } from "./format";
import type { CombinedStorage, StorageBox } from "./mesh-storage-api";

/* The combined storage as one bar: a piece per box, as wide as what the box
 * adds, filled as far as copies take it. Widths go through the CSSOM like
 * the capacity meter's. */

function Piece({ box }: { box: StorageBox }) {
  const piece = React.useRef<HTMLDivElement>(null);
  const part = box.free + box.used;
  React.useEffect(() => {
    setCssVar(piece.current, "--losos-part", String(part));
    setCssVar(piece.current, "--losos-kept", `${((box.used / part) * 100).toFixed(2)}%`);
  }, [part, box.used]);
  return (
    <div ref={piece} className="h-full min-w-2 grow-[var(--losos-part,1)] basis-0 overflow-hidden rounded-full border border-line bg-sunk">
      <div className="h-full w-[var(--losos-kept,0%)] bg-accent transition-[width] duration-500 ease-out" />
    </div>
  );
}

export function StorageBar({ view }: { view: CombinedStorage }) {
  const t = useT();
  const label = t("meshStorage.bar", {
    total: formatBytes(view.total),
    used: formatBytes(view.used),
    free: formatBytes(view.free),
  });
  return (
    <div
      role="img"
      aria-label={label}
      className="flex h-3 w-full gap-1"
    >
      {view.boxes
        .filter((box) => box.free + box.used > 0)
        .map((box) => (
          <Piece key={box.name} box={box} />
        ))}
    </div>
  );
}
