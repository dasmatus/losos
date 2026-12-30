import type { ReactNode } from "react";

import { KeylineIcon, type IconComponent } from "@/lib/icon";
import type { StoreLink } from "@/lib/app-stores";

/* One store's install badge, black in both themes as the stores' own are. A
 * store's own artwork is used where it may be (src/assets/stores/CREDITS.md);
 * the rest are drawn to match, with a plain icon and words that translate. */

type Artwork = { image: string; alt: string };
type Drawn = { icon: IconComponent; lead: string; name: string };

function Face(badge: Artwork | Drawn): ReactNode {
  if ("image" in badge) return <img src={badge.image} alt={badge.alt} className="m-0! block h-12! w-auto! max-w-none! rounded-none! border-0! p-0!" />;
  return (
    <span className="flex h-12 items-center gap-2 rounded-lg border border-[#a6a6a6] bg-black pr-3 pl-1.5 text-white">
      <span className="flex size-9 items-center justify-center rounded-lg bg-[#0f6e7c]">
        <KeylineIcon icon={badge.icon} size={22} strokeWidth={1.75} color="currentColor" aria-hidden="true" />
      </span>
      <span className="flex flex-col gap-0.5 whitespace-nowrap">
        <span className="text-[11px] leading-none">{badge.lead} </span>
        <span className="text-lg leading-none font-semibold tracking-tight">{badge.name}</span>
      </span>
    </span>
  );
}

export function StoreBadge({ to, web = false, ...badge }: { to: StoreLink; web?: boolean } & (Artwork | Drawn)) {
  return (
    <a
      href={to}
      data-store-badge=""
      {...(web ? { target: "_blank", rel: "noopener" } : {})}
      className="inline-flex rounded-lg no-underline! transition-opacity hover:opacity-85 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
    >
      <Face {...badge} />
    </a>
  );
}
