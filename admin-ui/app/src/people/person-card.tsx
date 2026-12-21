import * as React from "react";
import { ProfileCard } from "@/components/profile-card";
import { buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useLoaded } from "@/home/load";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { canHandTo, chatWithHref, composeMailHref } from "@/lib/intents";
import { useSiteLink } from "@/lib/site";
import { Mail, MessageSquare, MessagesSquare, Phone } from "@keyline-icons/react";
import { joinRooms, mailWith, sharedRooms, writtenBy, type SharedRoom } from "./activity";
import { ActivityList } from "./activity-list";
import { BookButton } from "./book-button";
import { mailLines, mapLoaded, roomLines, writtenLines } from "./happenings";
import { meet, type Met, type Who } from "./who";

/* What a person's name or picture opens anywhere on the box: their profile
 * in miniature, adding them to contacts, reaching them, and what the reader
 * shares with them in LosOS Chat, Mail and Forum. The box answers each part
 * for the reader alone, so the card shows nothing they could not open. */

function Reach({ href, icon, label }: { href: string; icon: IconComponent; label: string }) {
  return (
    <a href={href} aria-label={label} title={label} className={buttonVariants({ variant: "secondary", size: "icon-sm" })}>
      <KeylineIcon icon={icon} size={15} aria-hidden="true" />
    </a>
  );
}

function Actions({ met }: { met: Met }) {
  const t = useT();
  const link = useSiteLink();
  const chat = canHandTo("chat") ? met.matrixId : undefined;
  const mail = canHandTo("mail") ? met.emails[0] : undefined;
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
      <BookButton met={met} />
      {chat !== undefined && <Reach href={chatWithHref(chat)} icon={MessageSquare} label={t("contacts.act.chat")} />}
      {chat !== undefined && <Reach href={chatWithHref(chat, { call: "voice" })} icon={Phone} label={t("contacts.act.call")} />}
      {mail !== undefined && <Reach href={composeMailHref({ to: [mail] })} icon={Mail} label={t("contacts.act.mail")} />}
    </div>
  );
}

function Activity({ met, live }: { met: Met; live: readonly SharedRoom[] }) {
  const t = useT();
  const rooms = useLoaded(!met.self && canHandTo("chat"), async (signal) => {
    const listed = await sharedRooms(met, { signal }).catch(() => []);
    return joinRooms(listed, live);
  });
  const mail = useLoaded(!met.self && canHandTo("mail"), (signal) => mailWith(met, { signal }));
  const forum = useLoaded(met.name !== null, (signal) => writtenBy(met, { signal }));
  const parts = [rooms, mail, forum];
  if (parts.every((part) => part.state === "absent")) return null;
  const empty = parts.every((part) => part.state === "absent" || (part.state === "ready" && part.value.length === 0));
  if (empty && met.self) return null;
  return (
    <div className="flex flex-col gap-3 border-t border-hair px-2 py-3">
      {empty && <p className="px-2 text-[13px] text-ink">{t("profile.card.none")}</p>}
      <ActivityList id="chat" icon={MessageSquare} title={t("shell.nav.chat")} items={mapLoaded(rooms, (all) => roomLines(all, t))} />
      <ActivityList id="mail" icon={Mail} title={t("shell.nav.mail")} items={mapLoaded(mail, (all) => mailLines(all, t))} />
      <ActivityList id="forum" icon={MessagesSquare} title={t("shell.nav.forum")} items={mapLoaded(forum, (all) => writtenLines(all, t))} />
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
      <Activity met={met} live={live} />
    </>
  );
}
