import * as React from "react";
import { KnownMembership, type MatrixClient, type Room } from "matrix-js-sdk";
import type { SharedRoom } from "@/people/activity";
import { PersonPopover } from "@/people/person-popover";
import { boxBots, directRooms, isSpace, lastActive, localpart, plainBody, roomName } from "./model";

/* A name or a picture in LosOS Chat that opens the person's card. This page
 * holds the keys, so it can say what the box cannot: the rooms shared with
 * someone on another server, and what they last wrote in each. */

/** The last thing `id` wrote in `room` that this device could read. */
function lastSaid(room: Room, id: string): string | undefined {
  const theirs = room
    .getLiveTimeline()
    .getEvents()
    .filter((event) => event.getSender() === id && event.getType() === "m.room.message" && !event.isRedacted());
  const said = theirs.map((event) => plainBody(event.getContent())).filter((body) => body !== "");
  return said.at(-1);
}

function roomsWith(client: MatrixClient, id: string): SharedRoom[] {
  const direct = directRooms(client);
  return client
    .getRooms()
    .filter((room) => room.getMyMembership() === KnownMembership.Join && !isSpace(room))
    .filter((room) => room.getMember(id)?.membership === KnownMembership.Join)
    .map((room) => {
      const said = lastSaid(room, id);
      return {
        id: room.roomId,
        name: roomName(room),
        direct: direct.get(room.roomId) === id,
        at: lastActive(room) || null,
        ...(said === undefined ? {} : { said }),
      };
    });
}

export function ChatPerson({
  client,
  id,
  name,
  picture,
  className,
  children,
}: {
  client: MatrixClient;
  /** Null for a room with no one person behind it. */
  id: string | null;
  name: string;
  picture?: boolean;
  className?: string;
  children: React.ReactNode;
}) {
  if (id === null || boxBots.has(id)) return <>{children}</>;
  const here = id.endsWith(`:${client.getDomain() ?? ""}`);
  return (
    <PersonPopover
      who={{ matrixId: id, displayName: name, ...(here ? { name: localpart(id) } : {}) }}
      rooms={() => roomsWith(client, id)}
      picture={picture ?? false}
      {...(className === undefined ? {} : { className })}
    >
      {children}
    </PersonPopover>
  );
}
