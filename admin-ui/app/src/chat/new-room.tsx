import * as React from "react";
import { type MatrixClient, Preset, Visibility } from "matrix-js-sdk";

import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Spinner } from "@/components/ui/spinner";
import { Switch } from "@/components/ui/switch";
import { useT } from "@/lib/i18n-react";
import { addToSpace, ENCRYPTION, failed, Row } from "./dialogs";
import { isAssistant, RoomInvites } from "./room-invites";
import { slotState } from "./rtc";

export interface NewRoomProps {
  client: MatrixClient;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  space: string | null;
  asSpace?: boolean;
  onCreated: (roomId: string) => void;
}

/** A new room, or a new space: name, topic, who is in it, who may join,
 *  encryption. Assistants are invited like anyone else. */
export function NewRoomDialog({ client, open, onOpenChange, space, asSpace = false, onCreated }: NewRoomProps) {
  const t = useT();
  const ids = React.useId();
  const [name, setName] = React.useState("");
  const [topic, setTopic] = React.useState("");
  const [open_, setPublic] = React.useState(false);
  const [encrypted, setEncrypted] = React.useState(true);
  const [invited, setInvited] = React.useState<string[]>([]);
  const [busy, setBusy] = React.useState(false);
  // An assistant holds no keys: it hears a room only in the clear.
  const inTheClear = invited.some(isAssistant);
  const sealed = encrypted && !inTheClear;
  React.useEffect(() => {
    if (open) {
      setName("");
      setTopic("");
      setPublic(false);
      setEncrypted(true);
      setInvited([]);
    }
  }, [open]);

  const create = async (): Promise<void> => {
    setBusy(true);
    try {
      const alias = open_ ? name.trim().toLowerCase().replace(/[^a-z0-9._=-]+/g, "-").replace(/^-+|-+$/g, "") : "";
      const { room_id } = await client.createRoom({
        name: name.trim(),
        ...(topic.trim() !== "" ? { topic: topic.trim() } : {}),
        preset: open_ ? Preset.PublicChat : Preset.PrivateChat,
        visibility: open_ ? Visibility.Public : Visibility.Private,
        ...(invited.length > 0 ? { invite: invited } : {}),
        ...(alias !== "" ? { room_alias_name: alias } : {}),
        ...(asSpace ? { creation_content: { type: "m.space" }, power_level_content_override: { events_default: 100 } } : {}),
        // A private room can hold calls from the start (MSC4196 asks for
        // the slot at creation); a public one cannot, until an admin
        // starts one.
        initial_state: asSpace || !sealed ? [] : open_ ? [ENCRYPTION] : [ENCRYPTION, slotState],
      });
      if (space !== null) await addToSpace(client, space, room_id);
      onOpenChange(false);
      onCreated(room_id);
    } catch (error) {
      failed(t, error);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy="chat-new-room">
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void create();
        }}
      >
        <DialogHeader>
          <DialogTitle id="chat-new-room">{asSpace ? t("chat.newSpace.title") : t("chat.newRoom.title")}</DialogTitle>
          <DialogDescription>{asSpace ? t("chat.newSpace.lead") : t("chat.newRoom.lead")}</DialogDescription>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-3">
          <Field>
            <FieldLabel htmlFor={`${ids}-name`}>{t("chat.newRoom.name")}</FieldLabel>
            <Input id={`${ids}-name`} value={name} onChange={(event) => setName(event.target.value)} required maxLength={120} autoFocus />
          </Field>
          <Field>
            <FieldLabel htmlFor={`${ids}-topic`}>{t("chat.newRoom.topic")}</FieldLabel>
            <Input id={`${ids}-topic`} value={topic} onChange={(event) => setTopic(event.target.value)} maxLength={500} />
          </Field>
          {!asSpace && open && <RoomInvites client={client} invited={invited} onChange={setInvited} />}
          <Row label={t("chat.newRoom.public")} hint={open_ ? t("chat.newRoom.publicOn") : t("chat.newRoom.publicOff")}>
            <Switch isSelected={open_} onChange={(on) => { setPublic(on); if (on) setEncrypted(false); }} aria-label={t("chat.newRoom.public")} />
          </Row>
          {!asSpace && (
            <Row label={t("chat.newRoom.encrypted")} hint={inTheClear ? t("chat.newRoom.inTheClear") : t("chat.newRoom.encryptedHint")}>
              <Switch isSelected={sealed} isDisabled={inTheClear} onChange={setEncrypted} aria-label={t("chat.newRoom.encrypted")} />
            </Row>
          )}
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={() => onOpenChange(false)}>
            {t("chat.dialog.cancel")}
          </Button>
          <Button type="submit" disabled={busy || name.trim() === ""}>
            {busy && <Spinner size={14} />}
            {t("chat.dialog.create")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
