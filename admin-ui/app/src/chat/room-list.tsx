import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { KnownMembership, type MatrixClient } from "matrix-js-sdk";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { isBot, useBotsAllowed, useShowBots } from "./bot-filter";
import { directPartner, directRooms, isSpace, lastActive, ROOM_EVENTS, useEmitted } from "./model";
import type { OpenPlace } from "./route";
import { RoomRow } from "./room-row";
import { SuperDuperSecureList } from "./secure/list";
import { useStartActions } from "./start-actions";
import { Bot, Plus, UserPlus, Users } from "@keyline-icons/react";

export interface RoomListProps {
  client: MatrixClient;
  current: string | null;
  /** The open thread, in `current`. */
  thread: string | null;
  onOpen: OpenPlace;
  onNewRoom: () => void;
  onNewChat: () => void;
  onJoin: () => void;
  /** Buttons at the foot of the list: the message keys, notifications. */
  tools: React.ReactNode;
}

function Section({ title, children, action }: { title: string; children: React.ReactNode; action?: React.ReactNode }) {
  return (
    <section className="mt-3 first:mt-1">
      <div className="flex items-center justify-between px-2 pb-1">
        <h2 className="text-[11.5px] font-semibold tracking-wide text-faint uppercase">{title}</h2>
        {action}
      </div>
      <ul className="flex flex-col gap-0.5">{children}</ul>
    </section>
  );
}

/** Invites, people and rooms, newest first, each with its threads under it.
 *  Finding one by name is the sidebar search's job (palette/chats.ts). */
export function RoomList({ client, current, thread, onOpen, onNewRoom, onNewChat, onJoin, tools }: RoomListProps) {
  const t = useT();
  const tick = useEmitted(client, ROOM_EVENTS);
  const [showBots, setShowBots] = useShowBots();
  const aiOn = useBotsAllowed();
  useStartActions(onNewChat, onNewRoom);

  const { invites, people, rooms } = React.useMemo(() => {
    const direct = directRooms(client);
    const shown = client
      .getRooms()
      .filter((room) => !isSpace(room))
      .sort((a, b) => lastActive(b) - lastActive(a));
    return {
      invites: shown.filter((room) => room.getMyMembership() === KnownMembership.Invite),
      people: shown.filter((room) => {
        const partner = room.getMyMembership() === KnownMembership.Join ? directPartner(client, room, direct) : null;
        return partner !== null && ((aiOn && showBots) || !isBot(partner));
      }),
      rooms: shown.filter((room) => room.getMyMembership() === KnownMembership.Join && directPartner(client, room, direct) === null),
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [client, tick, showBots, aiOn]);

  const plus = (label: string, onClick: () => void, icon = Plus) => (
    <Button variant="ghost" size="icon-sm" aria-label={label} title={label} onClick={onClick}>
      <KeylineIcon icon={icon} className="size-4" />
    </Button>
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="min-h-0 flex-1 overflow-y-auto px-2 py-2">
        <SuperDuperSecureList />
        {invites.length > 0 && (
          <Section title={t("chat.list.invites")}>
            {invites.map((room) => (
              <RoomRow key={room.roomId} client={client} room={room} current={current} thread={thread} onOpen={onOpen} invite />
            ))}
          </Section>
        )}
        <Section
          title={t("chat.list.people")}
          action={
            <span className="flex items-center gap-1">
              {aiOn && <Button variant="ghost" size="icon-sm" className={cn(showBots && "text-accent")} aria-pressed={showBots} aria-label={t(showBots ? "chat.list.hideBots" : "chat.list.showBots")} title={t(showBots ? "chat.list.hideBots" : "chat.list.showBots")} onClick={() => setShowBots(!showBots)} data-show-bots>
                <KeylineIcon icon={Bot} className="size-4" />
              </Button>}
              {plus(t("chat.list.newChat"), onNewChat, UserPlus)}
            </span>
          }
        >
          {people.map((room) => (
            <RoomRow key={room.roomId} client={client} room={room} current={current} thread={thread} onOpen={onOpen} />
          ))}
          {people.length === 0 && <li className="px-2 py-1 text-[12.5px] text-faint">{t("chat.list.noPeople")}</li>}
        </Section>
        <Section
          title={t("chat.list.rooms")}
          action={
            <span className="flex items-center gap-1">
              {plus(t("chat.list.join"), onJoin, Users)}
              {plus(t("chat.list.newRoom"), onNewRoom)}
            </span>
          }
        >
          {rooms.map((room) => (
            <RoomRow key={room.roomId} client={client} room={room} current={current} thread={thread} onOpen={onOpen} />
          ))}
          {rooms.length === 0 && <li className="px-2 py-1 text-[12.5px] text-faint">{t("chat.list.noRooms")}</li>}
        </Section>
      </div>
      <div className="flex shrink-0 items-center justify-end gap-1 px-4 pb-1">{tools}</div>
    </div>
  );
}
