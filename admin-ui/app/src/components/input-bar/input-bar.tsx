import * as React from "react";
import { X } from "@keyline-icons/react";
import { useDetailsCheck } from "@/components/details";
import { MarkdownField } from "@/components/markdown-field";
import type { MentionFieldHandle } from "@/components/mention-field";
import { useMentions, type MentionOptions } from "@/components/mention-picker";
import { Button } from "@/components/ui/button";
import { EmojiButton } from "@/emoji/emoji-button";
import { insertAtCaret } from "@/emoji/insert";
import type { HandbookEntry } from "@/lib/handbook";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { AttachButtons } from "./attach-buttons";
import { SendButton, VoiceButton } from "./last-button";
import { useUploads } from "./use-uploads";
import { useVoice, type Voice } from "./use-voice";

export interface InputBarProps {
  /** The text box, for a caller that puts the caret there. */
  area: React.RefObject<MentionFieldHandle | null>;
  value: string;
  onChange: (text: string) => void;
  placeholder: string;
  /** What the text box is called, when the placeholder is not enough. */
  label?: string;
  /** Enter sends, Shift+Enter breaks a line. Without it the bar is a text
   *  to be saved some other way: Enter breaks a line, and the microphone
   *  stays where the send button would come. */
  onSend?: (text: string) => void;
  /** Sends one file, or throws with why not. */
  onFile: (file: File) => Promise<void>;
  onVoice: (voice: Voice) => Promise<void>;
  names?: ReadonlyMap<string, string>;
  mentions?: MentionOptions;
  /** What is being answered or changed, above the text, and how to stop. */
  banner?: React.ReactNode;
  onCancel?: () => void;
  /** An existing message is being changed: words only, no files or voice. */
  editing?: boolean;
  /** Nothing may be sent for now. */
  locked?: boolean;
  /** Told when writing starts and stops. */
  onTyping?: (on: boolean) => void;
  /** More buttons, after the emoji. */
  extra?: (recording: boolean) => React.ReactNode;
  autoFocus?: boolean;
  /** The page of the handbook a failure leads to. */
  help?: HandbookEntry;
  /** A text of many lines: one box, its buttons in a row under the words. */
  tall?: boolean;
}

/** The box people write into, in LosOS Chat and in the issues of LosOS
 *  Repos: files, LosOS Cloud, Markdown with @ names, emoji, voice, send. */
export function InputBar({ area, value, onChange, placeholder, label, onSend, onFile, onVoice, names, mentions: options, banner, onCancel, editing = false, locked = false, onTyping, extra, autoFocus, help = "chat", tall = false }: InputBarProps) {
  const t = useT();
  const mentions = useMentions(area, onChange, options);
  const details = useDetailsCheck();
  const uploads = useUploads(onFile, help);
  const voice = useVoice((made) => {
    if (!locked) void uploads.track(t("chat.composer.voiceName"), () => onVoice(made));
  }, help);
  const attach = (files: File[]): void => {
    if (!locked && !editing) void uploads.attach(files);
  };

  const send = async (): Promise<void> => {
    const text = value.trim();
    if (onSend === undefined || text === "" || locked) return;
    // Card and ID numbers are asked about first; "Don't send" keeps the text.
    if (await details.check(text)) onSend(text);
  };

  const attachButtons = <AttachButtons onFiles={attach} disabled={editing} locked={locked} action={onSend === undefined ? undefined : t("chat.composer.send")} help={help} />;

  return (
    <div
      className={
        tall
          ? "rounded-control border border-line bg-surface transition-[border-color,box-shadow] duration-150 hover:border-muted/60 focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/35"
          : "border-t border-line bg-surface px-3 pt-2 pb-3"
      }
      data-input-bar
      onDragOver={(event) => event.preventDefault()}
      onDrop={(event) => {
        event.preventDefault();
        attach([...event.dataTransfer.files]);
      }}
    >
      {banner !== undefined && banner !== null && (
        <div className="mb-2 flex items-center gap-2 rounded-control bg-sunk px-3 py-1.5 text-[12.5px] text-muted">
          <span className="min-w-0 flex-1 truncate">{banner}</span>
          <Button variant="ghost" size="icon-xs" className="-my-1 hover:bg-surface" aria-label={t("chat.composer.cancel")} onClick={onCancel}>
            <KeylineIcon icon={X} className="size-3.5" />
          </Button>
        </div>
      )}
      {uploads.count > 0 && <p className={cn("mb-1 text-[12px] text-muted", tall && "px-3 pt-2")}>{t("chat.composer.uploading", { count: uploads.count })}</p>}
      <div className={cn("flex gap-1", tall ? "flex-wrap items-center px-1 pb-1" : "items-end")}>
        {!tall && attachButtons}
        <MarkdownField
          ref={area}
          rows={1}
          value={value}
          names={names}
          autoFocus={autoFocus}
          placeholder={voice.recording ? t("chat.composer.recording") : placeholder}
          aria-label={label ?? placeholder}
          disabled={voice.recording}
          className={cn("max-h-[33vh] text-[14.5px] leading-snug", tall ? "-mx-1 min-h-28 w-auto basis-full cursor-text border-0 bg-transparent focus-within:ring-0" : "min-h-9 flex-1")}
          onChange={(next) => {
            onChange(next);
            mentions.sync();
            onTyping?.(next !== "");
          }}
          onSelect={mentions.sync}
          onPaste={(event) => {
            const pasted = [...event.clipboardData.files];
            if (pasted.length > 0) {
              event.preventDefault();
              attach(pasted);
            }
          }}
          onBlur={() => onTyping?.(false)}
          onKeyDown={(event) => {
            if (mentions.onKeyDown(event)) {
              event.preventDefault();
              return;
            }
            if (onSend !== undefined && event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              void send();
            } else if (event.key === "Escape") onCancel?.();
          }}
        />
        {mentions.picker}
        {tall && attachButtons}
        <EmojiButton
          onPick={(emoji) => {
            // It goes in where the caret was, and the caret lands after it.
            insertAtCaret(area.current, value, emoji, onChange);
            onTyping?.(true);
          }}
          returnFocus={() => area.current?.focus()}
          disabled={voice.recording}
        />
        {extra?.(voice.recording)}
        {onSend === undefined || (value.trim() === "" && !editing) ? (
          <VoiceButton recording={voice.recording} locked={locked} onClick={() => void voice.toggle()} />
        ) : (
          <SendButton locked={locked} onClick={() => void send()} />
        )}
      </div>
      {uploads.dialog}
      {details.dialog}
    </div>
  );
}
