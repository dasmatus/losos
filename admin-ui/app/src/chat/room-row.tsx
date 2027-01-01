/* One conversation in LosOS Chat's list, with what is unread and its
 * threads: an entry like the sidebar's others, whose last message is its
 * tooltip, and on a phone a bigger row with the face and that message. */

import * as React from "react";
import type { MatrixClient, Room } from "matrix-js-sdk";
import { Hint } from "@/components/hint";
import { ChatRowLabel, conversationIcon } from "@/components/sidebar-chat-row";
import { RowButton } from "@/components/ui/row-button";
import { SidebarMenuSubButton, SidebarMenuSubItem, useSidebar } from "@/components/ui/sidebar";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Avatar } from "./avatar";
import { directPartner, directRooms, memberName, plainBody, roomName, unread } from "./model";
import { PreviewLine } from "./preview-line";
import type { OpenPlace } from "./route";
import { isStartNotice } from "./rtc";
import { ThreadRows } from "./thread-rows";
import { typingLabel, typingMembers } from "./typing";
import { TypingFaces } from "./typing-faces";
import { useTypingTick } from "./use-typing";

/** The last message's line under the room's name. A picture, file or
 *  voice message says so rather than showing its file name. */
function preview(room: Room, attachment: string): string {
  const last = [...room.getLiveTimeline().getEvents()]
    .reverse()
    .find((ev) => (ev.getType() === "m.room.message" || ev.getType() === "m.room.encrypted") && !isStartNotice(ev.getContent()));
  if (last === undefined) return "";
  const content = last.getContent();
  const text = typeof content["msgtype"] !== "string" || ["m.text", "m.emote", "m.notice"].includes(content["msgtype"]);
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

export interface RoomRowProps {
  client: MatrixClient;
  room: Room;
  /** The open conversation, and the open thread in it. */
  current: string | null;
  thread: string | null;
  onOpen: OpenPlace;
  invite?: boolean;
}

/** One conversation in the list, with its threads under it. */
export function RoomRow({ client, room, current, thread, onOpen, invite }: RoomRowProps) {
  const t = useT();
  const { isMobile } = useSidebar();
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
  const threads = invite !== true && <ThreadRows client={client} room={room} current={here ? thread : null} onOpen={(id) => onOpen(room.roomId, id)} />;
  const open = { onClick: () => onOpen(room.roomId), "aria-current": active ? ("page" as const) : undefined };

  if (!isMobile) {
    const button = (
      <SidebarMenuSubButton isActive={active} {...open}>
        <ChatRowLabel icon={conversationIcon(directPartner(client, room, directRooms(client)))} name={roomName(room)} active={active}>
          {typers.length > 0 && (
            <span role="img" aria-label={shown} data-typing="" className="inline-flex shrink-0 items-center gap-1">
              <TypingFaces client={client} room={room} typers={typers} max={2} />…
            </span>
          )}
          <Unread counts={counts} />
        </ChatRowLabel>
      </SidebarMenuSubButton>
    );
    return (
      <SidebarMenuSubItem>
        {shown === "" ? button : <Hint text={typers.length > 0 ? shown : <span className="line-clamp-4"><PreviewLine text={shown} /></span>} focusable={false} forward>{button}</Hint>}
        {threads}
      </SidebarMenuSubItem>
    );
  }
  return (
    <li>
      <RowButton {...open} className="gap-2.5">
        <Avatar client={client} id={face ?? room.roomId} name={roomName(room)} mxc={room.getMxcAvatarUrl() ?? (face === null ? null : room.getMember(face)?.getMxcAvatarUrl())} size={32} />
        <span className="min-w-0 flex-1">
          <span className={cn("block truncate text-[13.5px]", counts.total > 0 ? "font-semibold" : "font-medium")}>{roomName(room)}</span>
          {shown !== "" && (
            <span className={cn("flex items-center gap-1.5 text-[12px]", typers.length > 0 ? "text-accent" : "text-ink")}>
              <TypingFaces client={client} room={room} typers={typers} max={3} />
              <span className="min-w-0 truncate">{typers.length > 0 ? shown : <PreviewLine text={shown} />}</span>
            </span>
          )}
        </span>
        <Unread counts={counts} />
      </RowButton>
      {threads}
    </li>
  );
}

/** How many messages wait, in red where one of them names this person. */
function Unread({ counts }: { counts: ReturnType<typeof unread> }) {
  const t = useT();
  if (counts.total === 0) return null;
  return (
    <span
      className={cn("min-w-5 shrink-0 rounded-full px-1.5 text-center text-[11px] leading-5 font-semibold text-surface tabular-nums", counts.highlight > 0 ? "bg-crit" : "bg-accent")}
      aria-label={t("chat.list.unread", { count: counts.total })}
    >
      {counts.total}
    </span>
  );
}
