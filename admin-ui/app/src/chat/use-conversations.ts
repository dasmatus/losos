/* Writes the conversation list down for the search in the sidebar
 * (lib/conversations.ts): newest first, as the list on this page has it. */

import * as React from "react";
import { KnownMembership, type MatrixClient } from "matrix-js-sdk";
import { type Conversation, keepConversations } from "@/lib/conversations";
import { directPartner, directRooms, isSpace, lastActive, ROOM_EVENTS, roomName, useEmitted } from "./model";
import type { Signed } from "./session";

function conversations(client: MatrixClient): Conversation[] {
  const direct = directRooms(client);
  const listed = new Set<string>([KnownMembership.Join, KnownMembership.Invite]);
  return client
    .getRooms()
    .filter((room) => !isSpace(room) && listed.has(room.getMyMembership()))
    .sort((a, b) => lastActive(b) - lastActive(a))
    .map((room) => ({
      id: room.roomId,
      name: roomName(room),
      person: directPartner(client, room, direct),
      invite: room.getMyMembership() === KnownMembership.Invite,
    }));
}

export function useKeptConversations({ client, name }: Signed): void {
  const tick = useEmitted(client, ROOM_EVENTS);
  React.useEffect(() => keepConversations(name, conversations(client)), [client, name, tick]);
}
