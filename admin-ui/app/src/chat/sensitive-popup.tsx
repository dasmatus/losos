import * as React from "react";
import type { MatrixClient, MatrixEvent, Room } from "matrix-js-sdk";
import { RoomEvent } from "matrix-js-sdk";
import { KeylineIcon } from "@/lib/icon";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { combinedDetector, reasonKey, type Category } from "./sensitive/detector";
import { plainBody, roomName, sendContent, useEmitted } from "./model";
import { directPartner, directRooms } from "./model";
import {
  flagRoom,
  openSuperDuperConversation,
  readFlagged,
  readSwitched,
  setSwitched,
  superDuperJoinUrl,
  superDuperSecureApi,
  useSuperDuperSecure,
  type SuperDuperSwitched,
  type SensitiveCategory,
} from "./super-duper-secure";
import { ShieldLock } from "@keyline-icons/react";

function categoryOf(value: SensitiveCategory): Category {
  return value as Category;
}

function categoryFromDetector(value: Category): SensitiveCategory {
  return value as SensitiveCategory;
}

async function modelAllowed(): Promise<boolean> {
  try {
    const response = await fetch("/api/ai", { cache: "no-store", credentials: "same-origin" });
    if (response.status === 404) return true;
    if (!response.ok) return true;
    const answer = (await response.json()) as { disable?: unknown; sensitive?: unknown };
    return answer.disable !== true && answer.sensitive !== false;
  } catch {
    return true;
  }
}

function incomingTextEvents(room: Room, me: string): MatrixEvent[] {
  return room
    .getLiveTimeline()
    .getEvents()
    .filter((ev) => {
      if (ev.getType() !== "m.room.message") return false;
      if (ev.isRedacted()) return false;
      if (ev.getContent()["msgtype"] !== "m.text") return false;
      if (ev.getSender() === me) return false;
      return ev.getId() !== undefined;
    });
}

export function SensitivePopup({ client, room, draft = "" }: { client: MatrixClient; room: Room; draft?: string }) {
  const t = useT();
  const suggestions = useSuperDuperSecure();
  const suggestionsOn = suggestions?.suggestions === true;
  const roomId = room.roomId;
  const me = client.getSafeUserId();
  const [version, setVersion] = React.useState(0);
  const [busy, setBusy] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const [modelAllowedChecked, setModelAllowedChecked] = React.useState(false);
  const seen = React.useRef<Set<string>>(new Set());
  const flagged = readFlagged(roomId);
  const switched = readSwitched(roomId);
  void version;
  const active = suggestionsOn && flagged !== null && switched === null;
  const replaced = suggestionsOn && switched !== null;
  const tick = useEmitted(room, [RoomEvent.Timeline, RoomEvent.TimelineReset, RoomEvent.Redaction, RoomEvent.LocalEchoUpdated]);

  const modelAllowedNow = React.useRef(false);
  const detector = React.useMemo(() => combinedDetector({ modelAllowed: () => modelAllowedNow.current }), []);

  React.useEffect(() => {
    seen.current = new Set();
  }, [roomId]);

  React.useEffect(() => {
    let live = true;
    void modelAllowed().then((allowed) => {
      if (!live) return;
      modelAllowedNow.current = allowed;
      setModelAllowedChecked(true);
    });
    return () => {
      live = false;
    };
  }, []);

  const classify = React.useCallback(
    async (text: string): Promise<void> => {
      if (text.trim() === "") return;
      if (readSwitched(roomId) !== null) return;
      let category: Category | null = null;
      try {
        category = await detector.detect(text);
      } catch {
        return;
      }
      if (category === null) return;
      flagRoom(roomId, categoryFromDetector(category));
      setVersion((n) => n + 1);
    },
    [detector, roomId],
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

  const switchedOpen = (ref: SuperDuperSwitched): void => {
    if (ref.kind === "invitation") {
      window.location.hash = `#/super-duper-secure/join?link=${encodeURIComponent(ref.link)}`;
    } else {
      openSuperDuperConversation(ref);
    }
  };

  const switchRoom = async (): Promise<void> => {
    if (busy) return;
    const category = readFlagged(roomId);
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
      setSwitched(roomId, ref);
      setVersion((n) => n + 1);
      if (ref.kind !== "invitation") switchedOpen(ref);
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };

  if (replaced) {
    return (
      <Alert className="mx-3 mt-2 mb-1.5 shrink-0 border-accent-wash bg-accent-wash/40 px-3.5 py-2" data-super-duper-secure-suggestion>
        <KeylineIcon icon={ShieldLock} className="size-4 text-accent" aria-hidden="true" />
        <AlertDescription className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
          <span className="min-w-0 flex-1">{t("superDuperSecureMessaging.switched")}</span>
          <Button size="sm" variant="secondary" onClick={() => switchedOpen(switched)}>
            {t("superDuperSecureMessaging.openSwitched")}
          </Button>
        </AlertDescription>
      </Alert>
    );
  }

  if (!active) return null;
  const category = flagged === null ? null : categoryOf(flagged);
  if (category === null) return null;
  const reasonKeyName = reasonKey(category);
  return (
    <Alert className="mx-3 mt-2 mb-1.5 shrink-0" data-super-duper-secure-suggestion>
      <KeylineIcon icon={ShieldLock} className="size-4 text-accent" aria-hidden="true" />
      <AlertDescription className="flex flex-col gap-2">
        <span className="text-ink">{t(reasonKeyName as MessageKey)}</span>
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
