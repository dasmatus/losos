import * as React from "react";

import { canMove, type LookBackground } from "@/lib/look";
import { StillFrame } from "@/lib/still-frame";

/* The person's own picture in the Look pane's picker. A GIF plays here as
 * it does behind the page, and holds still for prefers-reduced-motion. */
export function OwnBackground({ background }: { background: Extract<LookBackground, { kind: "upload" }> }) {
  const { url } = background;
  const still = React.useSyncExternalStore(StillFrame.onChange, StillFrame.wanted) && canMove(background);
  const [frame, setFrame] = React.useState<{ url: string; still: string | null } | null>(null);

  React.useEffect(() => {
    if (!still) return;
    let gone = false;
    void StillFrame.of(url).then((made) => {
      if (!gone) setFrame({ url, still: made });
    });
    return () => {
      gone = true;
    };
  }, [still, url]);

  const src = still ? (frame?.url === url ? frame.still : null) : url;
  if (src === null) return <div className="size-full bg-sunk" />;
  return <img src={src} alt="" className="size-full object-cover" />;
}
