import * as React from "react";
import { KnownMembership, type MatrixClient, type Room } from "matrix-js-sdk";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Dialog, DialogBody, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { failed, PeoplePicker } from "./dialogs";
import { friendlyMemberLabel } from "./mentions";
import { roomName } from "./model";
import { isAssistant } from "./room-invites";
import { useBotsAllowed } from "./bot-filter";

/** Invite people and assistants to a room that exists. */
export function InviteDialog({ client, room, open, onOpenChange }: { client: MatrixClient; room: Room; open: boolean; onOpenChange: (open: boolean) => void }) {
  const t = useT();
  const botsOn = useBotsAllowed();
  const [busy, setBusy] = React.useState<string | null>(null);
  /* An assistant picked for a room it could not read. */
  const [refused, setRefused] = React.useState<string | null>(null);
  React.useEffect(() => setRefused(null), [open]);
  const exclude = React.useMemo(
    () => new Set(room.getMembers().filter((m) => m.membership === KnownMembership.Join || m.membership === KnownMembership.Invite).map((m) => m.userId)),
    [room, open],
  );
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy="chat-invite">
      <DialogHeader>
        <DialogTitle id="chat-invite">{t("chat.invite.title", { room: roomName(room) })}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-3">
        {refused !== null && (
          <Alert variant="warn" data-invite-refused>
            <AlertDescription>{t("chat.invite.encrypted", { name: friendlyMemberLabel(refused, "") })}</AlertDescription>
          </Alert>
        )}
        {open && (
          <PeoplePicker
            bots={botsOn}
            client={client}
            exclude={exclude}
            busy={busy}
            reload={0}
            onPick={(userId) => {
              if (isAssistant(userId) && room.hasEncryptionStateEvent()) {
                setRefused(userId);
                return;
              }
              setBusy(userId);
              client
                .invite(room.roomId, userId)
                .then(() => {
                  toast.done(t("chat.invite.sent", { name: friendlyMemberLabel(userId, "") }));
                  onOpenChange(false);
                })
                .catch((error: unknown) => failed(t, error))
                .finally(() => setBusy(null));
            }}
          />
        )}
      </DialogBody>
    </Dialog>
  );
}
