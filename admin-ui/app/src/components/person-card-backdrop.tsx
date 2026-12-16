import * as React from "react";

import type { Accent } from "@/lib/api";

/* Behind the card: the banner blurred, or their colour's wash when they set
 * none or it fails to load, under the veil. Gone on the narrow rail, where
 * only the picture is left. */
export function CardBackdrop({ banner, colour }: { banner: string | null; colour: Accent | undefined }) {
  const [failed, setFailed] = React.useState<string | null>(null);
  return (
    <span
      aria-hidden="true"
      data-slot="person-card-backdrop"
      data-accent={colour}
      className="absolute inset-0 -z-10 bg-person-wash group-data-[collapsible=icon]/sidebar:hidden"
    >
      {banner !== null && failed !== banner && (
        <img
          src={banner}
          alt=""
          draggable={false}
          data-testid="person-card-banner"
          className="absolute inset-0 size-full scale-125 object-cover blur-md"
          onError={() => setFailed(banner)}
        />
      )}
      <span className="absolute inset-0 bg-surface/60 transition-colors duration-150 group-hover/person:bg-surface/45 group-data-popup-open/person:bg-surface/45" />
    </span>
  );
}
