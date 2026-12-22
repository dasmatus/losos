import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { KnownMembership, type MatrixClient, type Room } from "matrix-js-sdk";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Avatar } from "./avatar";
import { PreviewLine } from "./preview-line";
import { isBot, useBotsAllowed, useShowBots } from "./bot-filter";
import { isStartNotice } from "./rtc";
import { directPartner, directRooms, isSpace, lastActive, memberName, plainBody, ROOM_EVENTS, roomName, unread, useEmitted } from "./model";
import type { OpenPlace } from "./route";
import { ThreadRows } from "./thread-rows";
import { SuperDuperSecureList } from "./secure/list";
import { typingLabel, typingMembers } from "./typing";
import { useTypingTick } from "./use-typing";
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
}

const TEXT_TYPES = new Set(["m.text", "m.emote", "m.notice"]);

/** The last message's line under the room's name. A picture, file or
 *  voice message says so rather than showing its file name. */
function preview(room: Room, attachment: string): string {
  const last = [...room.getLiveTimeline().getEvents()]
    .reverse()
    .find((ev) => (ev.getType() === "m.room.message" || ev.getType() === "m.room.encrypted") && !isStartNotice(ev.getContent()));
  if (last === undefined) return "";
  const content = last.getContent();
  const text = typeof content["msgtype"] !== "string" || TEXT_TYPES.has(content["msgtype"]);
  const body = last.isRedacted() ? "" : text ? plainBody(content) : attachment;
  const sender = last.getSender() ?? "";
  const who = sender === "" || sender === room.client.getUserId() ? "" : `${memberName(room, sender)}: `;
  return body === "" ? "" : `${who}${body}`;
}

/** Whose picture a room without its own shows: the other person of a
 *  direct chat, or of a room with just two people in it. */
function faceOf(client: MatrixClient, room: Room): string | null {
  if (room.getMxcAvatarUrl() !== null) return null;
  const partner = directPartner(client, room, directRooms(client));
  if (partner !== null) return partner;
  const others = room.getJoinedMembers().filter((member) => member.userId !== client.getSafeUserId());
  return others.length === 1 ? (others[0]?.userId ?? null) : null;
}

interface RoomRowProps extends Pick<RoomListProps, "client" | "current" | "thread" | "onOpen"> {
  room: Room;
  invite?: boolean;
}

function RoomRow({ client, room, current, thread, onOpen, invite }: RoomRowProps) {
  const t = useT();
  const counts = unread(room);
  const here = room.roomId === current;
  // An open thread is marked on its own row, not on the room's.
  const active = here && thread === null;
  // Typing is room-wide: one listener per row is enough to redraw the line.
  const typing = useTypingTick(client);
  const typers = React.useMemo(
    () => typingMembers(room, client.getSafeUserId()),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [room, client, typing],
  );
  const line = invite === true ? t("chat.list.invitedBy", { name: memberName(room, room.getMember(client.getSafeUserId())?.events.member?.getSender() ?? "") }) : preview(room, t("chat.reply.attachment"));
  const shown = typers.length > 0 ? typingLabel(typers, t) : line;
  const face = faceOf(client, room);
  return (
    <li>
      <button
        type="button"
        onClick={() => onOpen(room.roomId)}
        aria-current={active ? "page" : undefined}
        className={cn(
          "flex w-full items-center gap-2.5 rounded-control px-2 py-1.5 text-left",
          active ? "bg-accent-wash text-accent" : "text-ink hover:bg-sunk",
        )}
      >
        <Avatar client={client} id={face ?? room.roomId} name={roomName(room)} mxc={room.getMxcAvatarUrl() ?? (face === null ? null : room.getMember(face)?.getMxcAvatarUrl())} size={32} />
        <span className="min-w-0 flex-1">
          <span className={cn("block truncate text-[13.5px]", counts.total > 0 ? "font-semibold" : "font-medium")}>{roomName(room)}</span>
          {shown !== "" && (
            <span className={cn("block truncate text-[12px]", typers.length > 0 ? "text-accent" : "text-muted")}>
              {typers.length > 0 ? shown : <PreviewLine text={shown} />}
            </span>
          )}
        </span>
        {counts.total > 0 && (
          <span
            className={cn(
              "min-w-5 rounded-full px-1.5 text-center text-[11px] leading-5 font-semibold tabular-nums",
              counts.highlight > 0 ? "bg-crit text-surface" : "bg-accent text-surface",
            )}
            aria-label={t("chat.list.unread", { count: counts.total })}
          >
            {counts.total}
          </span>
        )}
      </button>
      {invite !== true && <ThreadRows client={client} room={room} current={here ? thread : null} onOpen={(id) => onOpen(room.roomId, id)} />}
    </li>
  );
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
export function RoomList({ client, current, thread, onOpen, onNewRoom, onNewChat, onJoin }: RoomListProps) {
  const t = useT();
  const tick = useEmitted(client, ROOM_EVENTS);
  const [showBots, setShowBots] = useShowBots();
  const aiOn = useBotsAllowed();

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

  const plus = (task: string, label: string, onClick: () => void, icon = Plus) => (
    <Button variant="ghost" size="icon-sm" aria-label={label} title={label} data-task={task} onClick={onClick}>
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
              {plus("new-chat", t("chat.list.newChat"), onNewChat, UserPlus)}
            </span>
          }
        >
          {people.map((room) => (
            <RoomRow key={room.roomId} client={client} room={room} current={current} thread={thread} onOpen={onOpen} />
          ))}
          {people.length === 0 && <li className="px-2 py-1 text-[12.5px] text-faint">{t("chat.list.noPeople")}</li>}
        </Section>
        <Section title={t("chat.list.rooms")} action={plus("new-room", t("chat.list.newRoom"), onNewRoom)}>
          {rooms.map((room) => (
            <RoomRow key={room.roomId} client={client} room={room} current={current} thread={thread} onOpen={onOpen} />
          ))}
          {rooms.length === 0 && <li className="px-2 py-1 text-[12.5px] text-faint">{t("chat.list.noRooms")}</li>}
        </Section>
        <div className="mt-4 px-2">
          <Button variant="secondary" size="sm" className="w-full" onClick={onJoin}>
            <KeylineIcon icon={Users} className="size-4" />
            {t("chat.list.join")}
          </Button>
        </div>
      </div>
    </div>
  );
}
