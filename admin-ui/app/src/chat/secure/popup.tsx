import * as React from "react";
import type { MatrixClient, Room } from "matrix-js-sdk";
import { RoomEvent } from "matrix-js-sdk";
import { KeylineIcon } from "@/lib/icon";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { LawOf } from "../sensitive/jurisdiction";
import { roomName, sendContent, useEmitted } from "../model";
import { directPartner, directRooms } from "../model";
import { superDuperSecureApi, useSuperDuperSecure, type SuperDuperSwitched } from "./api";
import { openSuperDuperConversation, superDuperJoinUrl } from "./route";
import { Held } from "./held";
import { useRoomChanges } from "./send-lock";
import { forgetOld, readSwitched, setSwitched } from "./storage";
import { useConfidentialityWatch } from "./watch";
import { copyText } from "@/lib/context-menu";
import { ShieldLock } from "@keyline-icons/react";

export function SensitivePopup({ client, room, draft = "" }: { client: MatrixClient; room: Room; draft?: string }) {
  const t = useT();
  const suggestions = useSuperDuperSecure();
  const suggestionsOn = suggestions?.suggestions === true;
  const roomId = room.roomId;
  const me = client.getSafeUserId();
  const scope = `${me}|${roomId}`;
  const [busy, setBusy] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const [copied, setCopied] = React.useState(false);
  const switched = readSwitched(scope);
  const replaced = suggestionsOn && switched !== null;
  const tick = useEmitted(room, [RoomEvent.Timeline, RoomEvent.TimelineReset, RoomEvent.Redaction, RoomEvent.LocalEchoUpdated]);
  const on = suggestionsOn && switched === null;
  useConfidentialityWatch({ room, me, scope, draft, on, tick });
  useRoomChanges();
  const ground = on ? Held.ground(scope) : null;

  React.useEffect(() => forgetOld(), []);

  const switchRoom = async (): Promise<void> => {
    if (busy || ground === null) return;
    setBusy(true);
    setFailed(false);
    try {
      const name = roomName(room);
      const group = directPartner(client, room, directRooms(client)) === null;
      let ref: SuperDuperSwitched;
      let link: string;
      if (group) {
        const created = await superDuperSecureApi.group(name);
        ref = { kind: "group", id: created.id };
        link = created.link;
      } else {
        const invitation = await superDuperSecureApi.invite();
        link = invitation.link;
        if (typeof invitation.id === "number" && Number.isInteger(invitation.id)) ref = { kind: "contact", id: invitation.id };
        else ref = { kind: "invitation", link };
      }
      const message = t("superDuperSecureMessaging.matrixInvitation", {
        name,
        link,
        join: superDuperJoinUrl(link),
      });
      await sendContent(client, roomId, { msgtype: "m.text", body: message });
      setSwitched(scope, ref);
      Held.moved(scope);
      if (ref.kind !== "invitation") openSuperDuperConversation(ref);
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };

  if (replaced) {
    return (
      <Alert className="mx-3 w-auto mt-2 mb-1.5 shrink-0 border-accent-wash bg-accent-wash/40 px-3.5 py-2" data-super-duper-secure-suggestion>
        <KeylineIcon icon={ShieldLock} className="size-4 text-accent" aria-hidden="true" />
        <AlertDescription className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
          <span className="min-w-0 flex-1">{t(switched.kind === "invitation" ? "superDuperSecureMessaging.switchedWaiting" : "superDuperSecureMessaging.switched")}</span>
          {switched.kind === "invitation" ? (
            <Button size="sm" variant="secondary" onClick={() => void copyText(switched.link).then(setCopied)}>
              {copied ? t("superDuperSecureMessaging.copied") : t("superDuperSecureMessaging.copyInvitation")}
            </Button>
          ) : (
            <Button size="sm" variant="secondary" onClick={() => openSuperDuperConversation(switched)}>
              {t("superDuperSecureMessaging.openSwitched")}
            </Button>
          )}
        </AlertDescription>
      </Alert>
    );
  }

  if (ground === null) return null;
  const law = LawOf.here();
  return (
    <Alert variant="warn" className="mx-3 w-auto mt-2 mb-1.5 shrink-0" data-super-duper-secure-suggestion>
      <KeylineIcon icon={ShieldLock} className="size-4" aria-hidden="true" />
      <AlertDescription className="flex flex-col gap-2" data-law-notice={ground.category}>
        <span className="font-medium text-ink">{t(LawOf.titleKey(law) as MessageKey)}</span>
        <span>{t(LawOf.reasonKey(ground.category, law) as MessageKey)}</span>
        <span className="flex flex-wrap items-center gap-2">
          <Button size="sm" disabled={busy} onClick={() => void switchRoom()}>
            {busy && <Spinner size={14} />}
            {t("superDuperSecureMessaging.switch")}
          </Button>
          <Button size="sm" variant="secondary" disabled={busy} onClick={() => Held.release(scope, ground)}>
            {t("superDuperSecureMessaging.notConfidential")}
          </Button>
          {failed && <span className="text-[12px] text-crit">{t("superDuperSecureMessaging.switchFailed")}</span>}
        </span>
      </AlertDescription>
    </Alert>
  );
}
