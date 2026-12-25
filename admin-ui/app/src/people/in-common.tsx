import { useMe } from "@/lib/api";
import { useLoaded } from "@/home/load";
import { useT } from "@/lib/i18n-react";
import { canHandTo } from "@/lib/intents";
import { Mail, MessageSquare, MessagesSquare } from "@keyline-icons/react";
import { joinRooms, mailWith, sharedRooms, writtenBy, type SharedRoom } from "./activity";
import { ActivityList } from "./activity-list";
import { mailLines, mapLoaded, roomLines, writtenLines } from "./happenings";
import type { Met } from "./who";

/** What the reader shares with someone in LosOS Chat, Mail and Forum. The
 *  box answers each for the reader alone. A page that lists their forum
 *  posts by itself leaves those out (`posts`). */
export function InCommon({ met, live, posts = true }: { met: Met; live: readonly SharedRoom[]; posts?: boolean }) {
  const t = useT();
  useMe(); // what the person may use decides what is drawn
  const rooms = useLoaded(!met.self && canHandTo("chat"), async (signal) => {
    const listed = await sharedRooms(met, { signal }).catch(() => []);
    return joinRooms(listed, live);
  });
  const mail = useLoaded(!met.self && canHandTo("mail"), (signal) => mailWith(met, { signal }));
  const forum = useLoaded(posts && met.name !== null, (signal) => writtenBy(met, { signal }));
  const parts = [rooms, mail, forum];
  if (parts.every((part) => part.state === "absent")) return null;
  const empty = parts.every((part) => part.state === "absent" || (part.state === "ready" && part.value.length === 0));
  if (empty && met.self) return null;
  return (
    <div data-in-common className="flex flex-col gap-3 px-2 py-3">
      {empty && <p className="px-2 text-[13px] text-ink">{t("profile.card.none")}</p>}
      <ActivityList id="chat" icon={MessageSquare} title={t("shell.nav.chat")} items={mapLoaded(rooms, (all) => roomLines(all, t))} />
      <ActivityList id="mail" icon={Mail} title={t("shell.nav.mail")} items={mapLoaded(mail, (all) => mailLines(all, t))} />
      <ActivityList id="forum" icon={MessagesSquare} title={t("shell.nav.forum")} items={mapLoaded(forum, (all) => writtenLines(all, t))} />
    </div>
  );
}
