import type { MatrixClient, Room, RoomMember } from "matrix-js-sdk";
import { AvatarGroup } from "@/components/ui/avatar-group";
import { Avatar } from "./avatar";
import { directPartner, directRooms } from "./model";

/** The faces of the people typing in a group chat. A direct chat has one
 *  other person, whose face is already on it, so there it draws nothing. */
export function TypingFaces({ client, room, typers, max }: { client: MatrixClient; room: Room; typers: readonly RoomMember[]; max?: number }) {
  if (typers.length === 0 || directPartner(client, room, directRooms(client)) !== null) return null;
  return (
    <AvatarGroup size="2xs" max={max} aria-hidden="true" data-typing-faces>
      {typers.map((typer) => (
        <Avatar key={typer.userId} client={client} id={typer.userId} name={typer.name} mxc={typer.getMxcAvatarUrl()} size={20} />
      ))}
    </AvatarGroup>
  );
}
