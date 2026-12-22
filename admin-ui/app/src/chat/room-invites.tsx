import * as React from "react";
import type { MatrixClient } from "matrix-js-sdk";
import { X } from "@keyline-icons/react";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Field, FieldLabel } from "@/components/ui/field";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Avatar } from "./avatar";
import { PeoplePicker } from "./dialogs";
import { useBotsAllowed } from "./bot-filter";
import { friendlyMemberLabel } from "./mentions";

/** An assistant's Matrix ID (backend/src/tag.rs), as in `openDirect`. */
export function isAssistant(userId: string): boolean {
  return /^@tag-[^:]+:/u.test(userId);
}

export interface RoomInvitesProps {
  client: MatrixClient;
  /** Matrix IDs, in the order they were picked. */
  invited: readonly string[];
  onChange: (invited: string[]) => void;
}

/** Who a new room starts with: people and assistants from one list. */
export function RoomInvites({ client, invited, onChange }: RoomInvitesProps) {
  const t = useT();
  const botsOn = useBotsAllowed();
  const exclude = React.useMemo(() => new Set([client.getSafeUserId(), ...invited]), [client, invited]);
  return (
    <Field>
      <FieldLabel>{t("chat.newRoom.invite")}</FieldLabel>
      {invited.length > 0 && (
        <ul className="flex flex-wrap gap-1.5" data-room-invites>
          {invited.map((userId) => {
            const name = friendlyMemberLabel(userId, "");
            return (
              <li key={userId} className="flex min-w-0 items-center gap-1.5 rounded-full border border-line py-0.5 pr-0.5 pl-1 text-[12.5px]">
                <Avatar client={client} id={userId} name={name} size={20} />
                <span className="truncate">{name}</span>
                <Button
                  type="button"
                  size="icon-sm"
                  variant="ghost"
                  className="size-6 rounded-full"
                  aria-label={t("chat.newRoom.uninvite", { name })}
                  onClick={() => onChange(invited.filter((one) => one !== userId))}
                >
                  <KeylineIcon icon={X} size={13} aria-hidden="true" />
                </Button>
              </li>
            );
          })}
        </ul>
      )}
      <PeoplePicker compact bots={botsOn} client={client} exclude={exclude} busy={null} reload={0} onPick={(userId) => onChange([...invited, userId])} />
      {invited.some(isAssistant) && (
        <Alert data-room-in-the-clear>
          <AlertDescription>{t("chat.newRoom.inTheClear")}</AlertDescription>
        </Alert>
      )}
    </Field>
  );
}
