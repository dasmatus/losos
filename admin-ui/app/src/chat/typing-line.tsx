import type { MatrixClient, Room } from "matrix-js-sdk";
import { useT } from "@/lib/i18n-react";
import { typingLabel, typingMembers } from "./typing";
import { TypingFaces } from "./typing-faces";
import { useTypingTick } from "./use-typing";

/** Who is typing, under a room's messages. It keeps its height while nobody
 *  is, so the messages do not move. */
export function TypingLine({ client, room, me }: { client: MatrixClient; room: Room; me: string }) {
  const t = useT();
  useTypingTick(client); // who is typing is the room's own state
  const typers = typingMembers(room, me);
  return (
    <p className="flex h-6 items-center gap-1.5 px-4 text-[12px] text-ink" aria-live="polite" data-typing-line>
      <TypingFaces client={client} room={room} typers={typers} />
      <span className="min-w-0 truncate">{typingLabel(typers, t)}</span>
    </p>
  );
}
