import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { useSendLocked } from "./secure/send-lock";
import type { MatrixClient, MatrixEvent, Room } from "matrix-js-sdk";
import { CloudPicker } from "@/components/cloud-picker";
import { Masked, useDetailsCheck } from "@/components/details";
import { MarkdownField } from "@/components/markdown-field";
import { type MentionFieldHandle } from "@/components/mention-field";
import { useMentions } from "@/components/mention-picker";
import { useSendCheck } from "@/components/send-check";
import { toast } from "@/components/ui/toast";
import { readCloudFile } from "@/lib/cloud-files";
import { useT } from "@/lib/i18n-react";
import { chatMessagePayload, mentionText } from "@/lib/mentions";
import { cn } from "@/lib/utils";
import { takeDraft, useCloud } from "./cloud";
import { memberNames, roomMemberMentions } from "./mentions";
import { sendFile } from "./media";
import { plainBody, sendContent } from "./model";
import { TypingNotifier } from "./typing";
import { Button } from "@/components/ui/button";
import { EmojiButton } from "@/emoji/emoji-button";
import { GifButton } from "./gifs/gif-button";
import { insertAtCaret } from "@/emoji/insert";
import { Cloud, Mic, Paperclip, Send, X } from "@keyline-icons/react";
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
  const cloud = useCloud();
  const [picking, setPicking] = React.useState(false);
  const area = React.useRef<MentionFieldHandle>(null);
  const names = React.useMemo(() => memberNames(room), [room]);
  const mentions = useMentions(area, setText, {
    extra: () => roomMemberMentions(room, client),
    toText: (m) => (m.kind === "person" && m.matrixId !== undefined ? m.matrixId : mentionText(m)),
  });
  const files = React.useRef<HTMLInputElement>(null);
  const typist = React.useRef<TypingNotifier | null>(null);
  if (typist.current === null) typist.current = new TypingNotifier(client, room.roomId);
  const [recording, setRecording] = React.useState<{ recorder: MediaRecorder; started: number } | null>(null);
  const [uploading, setUploading] = React.useState(0);
  const sendCheck = useSendCheck();
  const detailsCheck = useDetailsCheck();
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

  // The box grows with what is typed, up to a third of the window.
  React.useLayoutEffect(() => {
    const el = area.current?.node;
    if (el === undefined) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, Math.round(window.innerHeight / 3))}px`;
  }, [text]);

  const typing = (on: boolean): void => {
    typist.current?.update(on);
  };

  const send = async (): Promise<void> => {
    const body = text.trim();
    if (body === "" || locked) return;
    // Card and ID numbers are asked about first; "Don't send" keeps the text.
    if (!(await detailsCheck.check(body))) return;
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

  const attach = async (list: FileList | File[]): Promise<void> => {
    const chosen = locked ? [] : [...list];
    setUploading((n) => n + chosen.length);
    for (const file of chosen) {
      try {
        if (!(await sendCheck.check(file))) continue;
        await sendFile(client, room.roomId, file, file.name, threadRoot !== null ? { threadRoot } : {});
      } catch (error) {
        toast.error(t("chat.composer.uploadFailed", { name: file.name }), String(error), { help: "chat" });
      } finally {
        setUploading((n) => n - 1);
      }
    }
  };

  const record = async (): Promise<void> => {
    if (recording !== null) {
      recording.recorder.stop();
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const type = MediaRecorder.isTypeSupported("audio/ogg;codecs=opus") ? "audio/ogg;codecs=opus" : "audio/webm";
      const recorder = new MediaRecorder(stream, { mimeType: type });
      const chunks: Blob[] = [];
      const started = Date.now();
      recorder.ondataavailable = (event) => chunks.push(event.data);
      recorder.onstop = () => {
        for (const track of stream.getTracks()) track.stop();
        setRecording(null);
        const duration = Date.now() - started;
        if (duration < 700 || locked) return;
        const blob = new Blob(chunks, { type: type.split(";")[0] });
        setUploading((n) => n + 1);
        sendFile(client, room.roomId, blob, t("chat.composer.voiceName"), {
          durationMs: duration,
          extra: {
            "org.matrix.msc1767.audio": { duration },
            "org.matrix.msc3245.voice": {},
          },
          ...(threadRoot !== null ? { threadRoot } : {}),
        })
          .catch((error: unknown) => toast.error(t("chat.composer.uploadFailed", { name: t("chat.composer.voiceName") }), String(error), { help: "chat" }))
          .finally(() => setUploading((n) => n - 1));
      };
      recorder.start();
      setRecording({ recorder, started });
    } catch {
      toast.error(t("chat.composer.noMic"), undefined, { help: "chat" });
    }
  };

  // An emoji goes in where the caret was, and the caret lands after it.
  const insertEmoji = (emoji: string): void => {
    insertAtCaret(area.current, text, emoji, setText);
    typing(true);
  };

  const banner =
    editing !== null ? t("chat.composer.editing") : replyTo !== null ? t("chat.composer.replyingTo", { name: room.getMember(replyTo.getSender() ?? "")?.name ?? replyTo.getSender() ?? "" }) : null;

  return (
    <div
      className="border-t border-line bg-surface px-3 pt-2 pb-3"
      onDragOver={(event) => event.preventDefault()}
      onDrop={(event) => {
        event.preventDefault();
        if (event.dataTransfer.files.length > 0) void attach(event.dataTransfer.files);
      }}
    >
      {banner !== null && (
        <div className="mb-2 flex items-center gap-2 rounded-control bg-sunk px-3 py-1.5 text-[12.5px] text-muted">
          <span className="min-w-0 flex-1 truncate">
            <span className="font-medium text-ink">{banner}</span>
            {replyTo !== null && editing === null && <> · <Masked text={plainBody(replyTo.getContent())} still /></>}
          </span>
          <button type="button" aria-label={t("chat.composer.cancel")} className="rounded p-0.5 hover:bg-surface" onClick={() => { setText(""); onDone(); }}>
            <KeylineIcon icon={X} className="size-3.5" />
          </button>
        </div>
      )}
      {uploading > 0 && <p className="mb-1 text-[12px] text-muted">{t("chat.composer.uploading", { count: uploading })}</p>}
      <div className="flex items-end gap-1">
        <input
          ref={files}
          type="file"
          multiple
          hidden
          onChange={(event) => {
            if (event.currentTarget.files !== null) void attach(event.currentTarget.files);
            event.currentTarget.value = "";
          }}
        />
        <Button variant="ghost" size="icon-sm" aria-label={t("chat.composer.attach")} title={t(locked ? "superDuperSecureMessaging.sendLocked" : "chat.composer.attach")} onClick={() => files.current?.click()} disabled={editing !== null || locked} data-attach-locked={locked || undefined}>
          <KeylineIcon icon={Paperclip} className="size-4" />
        </Button>
        {cloud && (
          <Button variant="ghost" size="icon-sm" aria-label={t("chat.composer.fromCloud")} title={t(locked ? "superDuperSecureMessaging.sendLocked" : "chat.composer.fromCloud")} onClick={() => setPicking(true)} disabled={editing !== null || locked}>
            <KeylineIcon icon={Cloud} className="size-4" />
          </Button>
        )}
        <CloudPicker
          open={picking}
          onOpenChange={setPicking}
          multiple
          action={t("chat.composer.send")}
          onPick={(entries) => {
            Promise.all(entries.map((entry) => readCloudFile(entry.path)))
              .then((list) => attach(list))
              .catch((error: unknown) => toast.error(t("chat.share.failed"), error instanceof Error ? error.message : String(error), { help: "chat" }));
          }}
        />
        <MarkdownField
          ref={area}
          rows={1}
          value={text}
          names={names}
          placeholder={recording !== null ? t("chat.composer.recording") : placeholder}
          aria-label={placeholder}
          disabled={recording !== null}
          className="max-h-[33vh] min-h-9 flex-1 text-[14.5px] leading-snug"
          onChange={(next) => {
            setText(next);
            mentions.sync();
            typing(next !== "");
          }}
          onSelect={mentions.sync}
          onPaste={(event) => {
            const pasted = [...event.clipboardData.files];
            if (pasted.length > 0) {
              event.preventDefault();
              void attach(pasted);
            }
          }}
          onBlur={() => typing(false)}
          onKeyDown={(event) => {
            if (mentions.onKeyDown(event)) {
              event.preventDefault();
              return;
            }
            if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              void send();
            } else if (event.key === "Escape" && (editing !== null || replyTo !== null)) {
              setText("");
              onDone();
            }
          }}
        />
        {mentions.picker}
        <EmojiButton onPick={insertEmoji} returnFocus={() => area.current?.focus()} disabled={recording !== null} /><GifButton client={client} roomId={room.roomId} relation={relationFor(threadRoot, threadLatest, replyTo)} onSent={onDone} disabled={recording !== null || editing !== null || locked} />
        {text.trim() === "" && editing === null ? (
          <Button variant="ghost" size="icon-sm"
            disabled={locked && recording === null} data-record-locked={(locked && recording === null) || undefined}
            className={cn(recording !== null && "bg-crit text-surface hover:bg-crit hover:text-surface")}
            aria-label={recording !== null ? t("chat.composer.stopRecording") : t("chat.composer.record")}
            title={recording !== null ? t("chat.composer.stopRecording") : t(locked ? "superDuperSecureMessaging.sendLocked" : "chat.composer.record")}
            onClick={() => void record()}
          >
            <KeylineIcon icon={Mic} className="size-4" />
          </Button>
        ) : (
          <Button variant="ghost" size="icon-sm" className={cn("text-accent")} aria-label={t("chat.composer.send")} title={t(locked ? "superDuperSecureMessaging.sendLocked" : "chat.composer.send")} disabled={locked} data-send-locked={locked || undefined} onClick={() => void send()}>
            <KeylineIcon icon={Send} className="size-4" />
          </Button>
        )}
      </div>
      {sendCheck.dialog}
      {detailsCheck.dialog}
    </div>
  );
}
