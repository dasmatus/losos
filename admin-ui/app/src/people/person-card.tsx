import * as React from "react";
import { ProfileCard } from "@/components/profile-card";
import { buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useLoaded } from "@/home/load";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { useSiteLink } from "@/lib/site";
import { ArrowRight } from "@keyline-icons/react";
import { Reaching } from "./actions";
import type { SharedRoom } from "./activity";
import { InCommon } from "./in-common";
import { Medal } from "./page/medal";
import { pagedProfile } from "./page/api";
import { meet, type Met, type Who } from "./who";

/* What a person's name or picture opens anywhere on the box: their profile
 * in miniature with the accolades they put first, adding them to contacts,
 * reaching them, and what the reader shares with them in LosOS Chat, Mail
 * and Forum. The box answers each part for the reader alone, so the card
 * shows nothing they could not open. */

/** How many accolades the card has room for. */
const topAccolades = 3;

function Actions({ met }: { met: Met }) {
  const t = useT();
  const link = useSiteLink();
  if (met.self) {
    return (
      <div className="px-4 pb-4">
        {link("/settings/account", {
          className: buttonVariants({ variant: "secondary", size: "sm" }),
          children: t("profile.card.edit"),
        })}
      </div>
    );
  }
  return (
    <div className="flex flex-wrap items-center gap-2 px-4 pb-3">
      <Reaching met={met} />
    </div>
  );
}

/** The accolades they put first, and the way to the whole page. */
function Proud({ name }: { name: string }) {
  const t = useT();
  const link = useSiteLink();
  const page = useLoaded(true, (signal) => pagedProfile(name, { signal }));
  if (page.state === "absent") return null;
  const accolades = page.state === "ready" ? (page.value.page?.accolades ?? []) : [];
  return (
    <div className="flex flex-col gap-2 border-t border-hair px-4 py-3">
      {accolades.length > 0 && (
        <ul className="flex flex-col gap-1.5" aria-label={t("profile.page.accolades")} data-testid="person-card-accolades">
          {accolades.slice(0, topAccolades).map((accolade, at) => (
            <li key={`${at}-${accolade.title}`} className="flex min-w-0 items-center gap-2 text-[13px] text-ink">
              <Medal emblem={accolade.emblem} small />
              <span className="min-w-0 truncate">{accolade.title}</span>
            </li>
          ))}
        </ul>
      )}
      {link(`/people/${encodeURIComponent(name)}`, {
        className: "inline-flex items-center gap-1 self-start text-[13px] font-medium text-accent no-underline hover:underline",
        "data-testid": "person-card-page",
        children: (
          <>
            {t("profile.page.open")}
            <KeylineIcon icon={ArrowRight} size={14} aria-hidden="true" />
          </>
        ),
      })}
    </div>
  );
}

export function PersonCard({ who, live }: { who: Who; live: readonly SharedRoom[] }) {
  const [met, setMet] = React.useState<Met | null>(null);
  const asked = React.useRef(who);
  React.useEffect(() => {
    let here = true;
    void meet(asked.current).then((found) => {
      if (here) setMet(found);
    });
    return () => {
      here = false;
    };
  }, []);
  if (met === null) {
    return (
      <div aria-busy="true" className="pb-4">
        <Skeleton className="aspect-[3/1] w-full rounded-none" />
        <Skeleton className="mx-4 mt-4 h-4 w-1/2" />
        <Skeleton className="mx-4 mt-2 h-4 w-1/3" />
      </div>
    );
  }
  return (
    <>
      <ProfileCard profile={met.profile} look="mini" handle={met.handle} />
      <Actions met={met} />
      {met.name !== null && <Proud name={met.name} />}
      <div className="border-t border-hair empty:hidden">
        <InCommon met={met} live={live} />
      </div>
    </>
  );
}
