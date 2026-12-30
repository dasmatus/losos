import * as React from "react";
import type { MatrixClient, MatrixEvent, Room } from "matrix-js-sdk";
import { Masked } from "@/components/details";
import { InputBar } from "@/components/input-bar/input-bar";
import type { MentionFieldHandle } from "@/components/mention-field";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { chatMessagePayload, mentionText } from "@/lib/mentions";
import { takeDraft } from "./cloud";
import { GifButton } from "./gifs/gif-button";
import { sendFile } from "./media";
import { memberNames, roomMemberMentions } from "./mentions";
import { plainBody, sendContent } from "./model";
import { useSendLocked } from "./secure/send-lock";
import { TypingNotifier } from "./typing";

export interface ComposerProps {
  client: MatrixClient;
  room: Room;
  /** Write into a thread: its root event. */
  threadRoot?: string | null;
  /** The newest event in that thread, for the fallback reply. */
  threadLatest?: string | null;
  replyTo: MatrixEvent | null;
  editing: MatrixEvent | null;
  onDone: () => void;
  placeholder: string;
  /** One seed to type out (a pill or a link): applied once, then cleared. */
  seed?: { text: string; nonce: number } | null;
  onSeedApplied?: () => void;
  onDraftChange?: (text: string) => void;
}

/** Where a new message points: a reply, a thread, both, or nowhere. */
function relationFor(threadRoot: string | null, threadLatest: string | null, replyTo: MatrixEvent | null): Record<string, unknown> | null {
  if (threadRoot !== null) {
    const reply = replyTo?.getId() ?? threadLatest ?? threadRoot;
    return {
      rel_type: "m.thread",
      event_id: threadRoot,
      is_falling_back: replyTo === null,
      "m.in_reply_to": { event_id: reply },
    };
  }
  if (replyTo !== null) return { "m.in_reply_to": { event_id: replyTo.getId() } };
  return null;
}

/** Type, attach and record a message. Enter sends, Shift+Enter breaks a line. */
export function Composer({ client, room, threadRoot = null, threadLatest = null, replyTo, editing, onDone, placeholder, seed = null, onSeedApplied, onDraftChange }: ComposerProps) {
  const t = useT();
  // A share link from LosOS Cloud may leave words for this room's composer.
  const [text, setText] = React.useState(() => (threadRoot === null ? takeDraft(room.roomId) : ""));
  const area = React.useRef<MentionFieldHandle>(null);
  const names = React.useMemo(() => memberNames(room), [room]);
  const typist = React.useRef<TypingNotifier | null>(null);
  if (typist.current === null) typist.current = new TypingNotifier(client, room.roomId);
  const locked = useSendLocked(client, room);

  React.useEffect(() => {
    if (editing !== null) {
      // Start from the newest edit, so a second edit does not undo the first.
      const newest = room
        .getLiveTimeline()
        .getEvents()
        .filter((ev) => ev.getSender() === editing.getSender() && ev.getContent()["m.relates_to"]?.rel_type === "m.replace" && ev.getContent()["m.relates_to"]?.event_id === editing.getId())
        .at(-1);
      setText(plainBody((newest ?? editing).getContent()));
      area.current?.focus();
    }
  }, [editing]);
  React.useEffect(() => {
    if (replyTo !== null) area.current?.focus();
  }, [replyTo]);

  React.useEffect(() => {
    onDraftChange?.(text);
  }, [onDraftChange, text]);

  // A seed lands once, into whatever is typed already, and tells the
  // giver it was taken.
  React.useEffect(() => {
    if (seed === null) return;
    setText((current) => (current.trim() === "" ? seed.text : `${current}\n${seed.text}`));
    area.current?.focus();
    onSeedApplied?.();
    // The seed rides to the composer through RoomView; editing text is
    // what it changes, so its nonce is its identity.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [seed?.nonce]);

  // Leaving the room (or the page) takes the typing state with it: the
  // homeserver would forget it after five seconds anyway, but the other
  // side need not wait for that.
  React.useEffect(() => {
    const wire = typist.current;
    return () => wire?.stop();
  }, []);

  const typing = (on: boolean): void => {
    typist.current?.update(on);
  };

  const send = async (body: string): Promise<void> => {
    setText("");
    area.current?.focus();
    typing(false);
    const replyId = replyTo?.getSender() !== undefined && replyTo.getSender() !== client.getUserId() ? [replyTo.getSender() as string] : [];
    const payload = chatMessagePayload(body.startsWith("/me ") ? body.slice(4) : body, names, replyId);
    try {
      if (editing !== null) {
        await sendContent(client, room.roomId, {
          msgtype: "m.text",
          body: `* ${body}`,
          "m.new_content": { msgtype: "m.text", ...payload },
          "m.relates_to": { rel_type: "m.replace", event_id: editing.getId() },
          "m.mentions": {},
        });
      } else {
        const content: Record<string, unknown> = {
          msgtype: body.startsWith("/me ") ? "m.emote" : "m.text",
          ...payload,
        };
        const relation = relationFor(threadRoot, threadLatest, replyTo);
        if (relation !== null) content["m.relates_to"] = relation;
        await sendContent(client, room.roomId, content);
      }
    } catch (error) {
      // A message that did not go stays in the timeline with a retry.
      if (editing !== null) toast.error(t("chat.composer.editFailed"), String(error), { help: "chat" });
    }
    onDone();
  };

  const thread = threadRoot !== null ? { threadRoot } : {};
  const cancel = (): void => {
    setText("");
    onDone();
  };
  const answered = replyTo?.getSender() ?? "";

  return (
    <InputBar
      area={area}
      value={text}
      onChange={setText}
      names={names}
      mentions={{
        extra: () => roomMemberMentions(room, client),
        toText: (m) => (m.kind === "person" && m.matrixId !== undefined ? m.matrixId : mentionText(m)),
      }}
      placeholder={placeholder}
      onSend={(body) => void send(body)}
      onFile={(file) => sendFile(client, room.roomId, file, file.name, thread).then(() => undefined)}
      onVoice={({ blob, durationMs }) =>
        sendFile(client, room.roomId, blob, t("chat.composer.voiceName"), {
          durationMs,
          extra: {
            "org.matrix.msc1767.audio": { duration: durationMs },
            "org.matrix.msc3245.voice": {},
          },
          ...thread,
        }).then(() => undefined)
      }
      banner={
        editing !== null ? (
          <span className="font-medium text-ink">{t("chat.composer.editing")}</span>
        ) : replyTo !== null ? (
          <>
            <span className="font-medium text-ink">{t("chat.composer.replyingTo", { name: room.getMember(answered)?.name ?? answered })}</span> · <Masked text={plainBody(replyTo.getContent())} still />
          </>
        ) : null
      }
      onCancel={editing !== null || replyTo !== null ? cancel : undefined}
      editing={editing !== null}
      locked={locked}
      onTyping={typing}
      extra={(recording) => <GifButton client={client} roomId={room.roomId} relation={relationFor(threadRoot, threadLatest, replyTo)} onSent={onDone} disabled={recording || editing !== null || locked} />}
    />
  );
}
