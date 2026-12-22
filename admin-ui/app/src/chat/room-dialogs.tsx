import * as React from "react";
import type { MatrixClient, Room } from "matrix-js-sdk";

import { RoomSettingsDialog } from "./dialogs";
import { InviteDialog } from "./invite";

export type RoomDialog = "invite" | "settings";

interface RoomDialogsProps {
  client: MatrixClient;
  room: Room;
  open: RoomDialog | null;
  onOpen: (dialog: RoomDialog | null) => void;
  onLeft: () => void;
}

/** A room's settings and its invite picker. From the settings the picker
 *  opens over them: closing them to make room for it would close both, since
 *  a dialog's close event arrives after the next one opened. */
export function RoomDialogs({ client, room, open, onOpen, onLeft }: RoomDialogsProps) {
  const [over, setOver] = React.useState(false);
  return (
    <>
      <RoomSettingsDialog
        client={client}
        room={room}
        open={open === "settings"}
        onOpenChange={(o) => onOpen(o ? "settings" : null)}
        onLeft={onLeft}
        onInvite={() => setOver(true)}
      />
      <InviteDialog
        client={client}
        room={room}
        open={over || open === "invite"}
        onOpenChange={(o) => {
          setOver(o && open === "settings");
          if (!o && open === "invite") onOpen(null);
        }}
      />
    </>
  );
}
