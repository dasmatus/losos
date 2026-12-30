import * as React from "react";
import { KnownMembership, type MatrixClient, type Room } from "matrix-js-sdk";
import { ChatSection } from "@/components/sidebar-chat-row";
import { useSidebar } from "@/components/ui/sidebar";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { isBot, useBotsAllowed, useShowBots } from "./bot-filter";
import { ListAction } from "./list-action";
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
  /** Entries at the foot of the list: the message keys, notifications. */
  tools: React.ReactNode;
}

/** Invites, people and rooms, newest first, each with its threads under it.
 *  Finding one by name is the sidebar search's job (palette/chats.ts). */
export function RoomList({ client, current, thread, onOpen, onNewRoom, onNewChat, onJoin, tools }: RoomListProps) {
  const t = useT();
  const { isMobile } = useSidebar();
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

  const row = (room: Room, invite = false) => (
    <RoomRow key={room.roomId} client={client} room={room} current={current} thread={thread} onOpen={onOpen} invite={invite} />
  );

  return (
    <div className={cn(isMobile && "min-h-0 flex-1 overflow-y-auto px-2 py-2")}>
      <SuperDuperSecureList />
      {invites.length > 0 && (
        <ChatSection title={t("chat.list.invites")}>
          <Rows>{invites.map((room) => row(room, true))}</Rows>
        </ChatSection>
      )}
      <ChatSection
        title={t("chat.list.people")}
        action={
          <>
            {aiOn && <ListAction icon={Bot} label={t(showBots ? "chat.list.hideBots" : "chat.list.showBots")} className={cn(showBots && "text-accent")} aria-pressed={showBots} onClick={() => setShowBots(!showBots)} data-show-bots />}
            <ListAction icon={UserPlus} label={t("chat.list.newChat")} onClick={onNewChat} />
          </>
        }
      >
        <Rows>{people.map((room) => row(room))}</Rows>
      </ChatSection>
      <ChatSection
        title={t("chat.list.rooms")}
        action={
          <>
            <ListAction icon={Users} label={t("chat.list.join")} onClick={onJoin} />
            <ListAction icon={Plus} label={t("chat.list.newRoom")} onClick={onNewRoom} />
          </>
        }
      >
        <Rows>{rooms.map((room) => row(room))}</Rows>
      </ChatSection>
      <div className="mt-1.5">
        <Rows>{tools}</Rows>
      </div>
    </div>
  );
}

function Rows({ children }: { children: React.ReactNode }) {
  return <ul className="flex min-w-0 flex-col gap-0.5">{children}</ul>;
}
