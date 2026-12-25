/* The pulsing stage's avatar while a call goes out: the person a direct
 * chat is with, or the room itself otherwise, so it matches the title. */
import type { MatrixClient, Room } from "matrix-js-sdk";
import { Avatar } from "./avatar";
import { directPartner, directRooms, roomName } from "./model";

export function CallTitleAvatar({ client, room }: { client: MatrixClient; room: Room }) {
  const partner = directPartner(client, room, directRooms(client));
  const id = partner ?? room.roomId;
  const mxc =
    partner === null ? room.getMxcAvatarUrl() : (room.getMember(partner)?.getMxcAvatarUrl() ?? room.getMxcAvatarUrl());
  return <Avatar client={client} id={id} name={roomName(room)} mxc={mxc} size={64} />;
}
