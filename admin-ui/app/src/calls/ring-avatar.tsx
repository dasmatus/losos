/* A round avatar with Discord's pulsing call ring: two waves that grow out
 * from behind it and fade, plus a crisp ring on the avatar itself. */

import * as React from "react";
import { cn } from "@/lib/utils";

export function RingAvatar({
  pulsing = true,
  tone = "ok",
  children,
}: {
  pulsing?: boolean;
  tone?: "ok" | "accent";
  children: React.ReactNode;
}) {
  const wave = tone === "ok" ? "border-ok/60" : "border-accent/60";
  const ring = tone === "ok" ? "ring-ok/50" : "ring-accent/50";
  return (
    <div className="relative grid place-items-center">
      {pulsing ? (
        <>
          <span aria-hidden className={cn("call-ring-wave absolute inset-0", wave)} />
          <span aria-hidden className={cn("call-ring-wave-delayed absolute inset-0", wave)} />
        </>
      ) : null}
      <div
        className={cn(
          "relative z-10 rounded-full",
          pulsing && cn("ring-2 ring-offset-2 ring-offset-surface", ring),
        )}
      >
        {children}
      </div>
    </div>
  );
}
