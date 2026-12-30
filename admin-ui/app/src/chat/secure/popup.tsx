import * as React from "react";
import type { MatrixClient, Room } from "matrix-js-sdk";
import { RoomEvent } from "matrix-js-sdk";
import { KeylineIcon } from "@/lib/icon";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import type { Category } from "../sensitive/detector";
import { LawOf } from "../sensitive/jurisdiction";
import { plainBody, roomName, sendContent, useEmitted } from "../model";
import { directPartner, directRooms } from "../model";
import { superDuperSecureApi, useSuperDuperSecure, type SuperDuperSwitched } from "./api";
import { openSuperDuperConversation, superDuperJoinUrl } from "./route";
import { flagRoom, forgetUnscoped, readFlagged, readSwitched, setSwitched } from "./storage";
import { incomingTextEvents, modelAllowed, SharedDetector } from "./watch";
import { copyText } from "@/lib/context-menu";
import { ShieldLock } from "@keyline-icons/react";

export function SensitivePopup({ client, room, draft = "" }: { client: MatrixClient; room: Room; draft?: string }) {
  const t = useT();
  const suggestions = useSuperDuperSecure();
  const suggestionsOn = suggestions?.suggestions === true;
  const roomId = room.roomId;
  const me = client.getSafeUserId();
  const scope = `${me}|${roomId}`;
  const [version, setVersion] = React.useState(0);
  const [busy, setBusy] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const [modelAllowedChecked, setModelAllowedChecked] = React.useState(false);
  const seen = React.useRef<Set<string>>(new Set());
  const flagged = readFlagged(scope);
  const switched = readSwitched(scope);
  void version;
  const active = suggestionsOn && flagged !== null && switched === null;
  const replaced = suggestionsOn && switched !== null;
  const tick = useEmitted(room, [RoomEvent.Timeline, RoomEvent.TimelineReset, RoomEvent.Redaction, RoomEvent.LocalEchoUpdated]);

  const [copied, setCopied] = React.useState(false);
  const detector = SharedDetector.get();

  React.useEffect(() => {
    seen.current = new Set();
  }, [roomId]);

  React.useEffect(() => {
    let live = true;
    forgetUnscoped();
    void modelAllowed().then((allowed) => {
      if (!live) return;
      SharedDetector.allow(allowed);
      setModelAllowedChecked(true);
    });
    return () => {
      live = false;
    };
  }, []);

  const classify = React.useCallback(
    async (text: string): Promise<void> => {
      if (text.trim() === "") return;
      if (readSwitched(scope) !== null) return;
      let category: Category | null = null;
      try {
        category = await detector.detect(text);
      } catch {
        return;
      }
      if (category === null) return;
      flagRoom(scope, category);
      setVersion((n) => n + 1);
    },
    [detector, scope],
  );

  React.useEffect(() => {
    if (!suggestionsOn || switched !== null) return;
    if (draft.trim() === "") return;
    const handle = window.setTimeout(() => void classify(draft), 800);
    return () => window.clearTimeout(handle);
  }, [classify, draft, suggestionsOn, switched]);

  React.useEffect(() => {
    if (!suggestionsOn || switched !== null || !modelAllowedChecked) return;
    const events = incomingTextEvents(room, me).slice(-5);
    for (const ev of events) {
      const id = ev.getId();
      if (id === undefined || seen.current.has(id)) continue;
      seen.current.add(id);
      const body = plainBody(ev.getContent());
      if (body.trim() !== "") void classify(body);
    }
  }, [classify, me, modelAllowedChecked, room, suggestionsOn, switched, tick]);

  const switchRoom = async (): Promise<void> => {
    if (busy) return;
    const category = readFlagged(scope);
    if (category === null) return;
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
      setVersion((n) => n + 1);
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

  if (!active || flagged === null) return null;
  const category = flagged;
  const law = LawOf.here();
  return (
    <Alert variant="warn" className="mx-3 w-auto mt-2 mb-1.5 shrink-0" data-super-duper-secure-suggestion>
      <KeylineIcon icon={ShieldLock} className="size-4" aria-hidden="true" />
      <AlertDescription className="flex flex-col gap-2" data-law-notice={category}>
        <span className="font-medium text-ink">{t(LawOf.titleKey(law) as MessageKey)}</span>
        <span>{t(LawOf.reasonKey(category, law) as MessageKey)}</span>
        <span className="flex flex-wrap items-center gap-2">
          <Button size="sm" disabled={busy} onClick={() => void switchRoom()}>
            {busy && <Spinner size={14} />}
            {t("superDuperSecureMessaging.switch")}
          </Button>
          {failed && <span className="text-[12px] text-crit">{t("superDuperSecureMessaging.switchFailed")}</span>}
        </span>
      </AlertDescription>
    </Alert>
  );
}
