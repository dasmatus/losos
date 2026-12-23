/* One conversation in LosOS Chat's list: whose face, its name, the last
 * message or who is typing, what is unread, and its threads. */

import * as React from "react";
import type { MatrixClient, Room } from "matrix-js-sdk";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Avatar } from "./avatar";
import { directPartner, directRooms, memberName, plainBody, roomName, unread } from "./model";
import { PreviewLine } from "./preview-line";
import type { OpenPlace } from "./route";
import { isStartNotice } from "./rtc";
import { ThreadRows } from "./thread-rows";
import { typingLabel, typingMembers } from "./typing";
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
