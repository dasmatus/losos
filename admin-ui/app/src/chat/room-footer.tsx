/* What is under a room's messages: the assistant's suggestion, the notice
 * about SDSMM and the message box. A room switched to SDSMM keeps only the
 * notice, which leads to the conversation that goes on there. */

import * as React from "react";
import type { MatrixClient, MatrixEvent, Room } from "matrix-js-sdk";
import { useT } from "@/lib/i18n-react";
import { Composer } from "./composer";
import { roomName } from "./model";
import { SensitivePopup } from "./secure/popup";
import { SuggestPill } from "./suggest";

export interface RoomFooterProps {
  client: MatrixClient;
  room: Room;
  /** Whether the conversation was switched to SDSMM. */
  switched: boolean;
  replyTo: MatrixEvent | null;
  editing: MatrixEvent | null;
  onDone: () => void;
}

export function RoomFooter({ client, room, switched, replyTo, editing, onDone }: RoomFooterProps) {
  const t = useT();
  const [seed, setSeed] = React.useState<{ text: string; nonce: number } | null>(null);
  const [draft, setDraft] = React.useState("");
  return (
    <>
      {!switched && <SuggestPill room={room} seed={(text) => setSeed({ text, nonce: Date.now() })} />}
      <SensitivePopup client={client} room={room} draft={draft} />
      {!switched && (
        <Composer
          client={client}
          room={room}
          replyTo={replyTo}
          editing={editing}
          onDone={onDone}
          placeholder={t("chat.composer.placeholder", { room: roomName(room) })}
          seed={seed}
          onSeedApplied={() => setSeed(null)}
          onDraftChange={setDraft}
        />
      )}
    </>
  );
}
