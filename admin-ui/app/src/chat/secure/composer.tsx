/* The SDSMM message box: LosOS Chat's own composer field, emoji and send. */

import * as React from "react";
import { Send } from "@keyline-icons/react";
import { MarkdownField } from "@/components/markdown-field";
import type { MentionFieldHandle } from "@/components/mention-field";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { EmojiButton } from "@/emoji/emoji-button";
import { insertAtCaret } from "@/emoji/insert";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";

/** Type a message; Enter sends, Shift+Enter breaks a line. `onSend` says whether it went. */
export function SuperDuperComposer({ onSend }: { onSend: (text: string) => Promise<boolean> }) {
  const t = useT();
  const [text, setText] = React.useState("");
  const [sending, setSending] = React.useState(false);
  const area = React.useRef<MentionFieldHandle>(null);


  const send = async (): Promise<void> => {
    const body = text.trim();
    if (body === "" || sending) return;
    setSending(true);
    if (await onSend(body)) setText("");
    setSending(false);
    area.current?.focus();
  };

  return (
    <div className="border-t border-line bg-surface px-3 pt-2 pb-3">
      <div className="flex items-end gap-1">
        <MarkdownField
          ref={area}
          rows={1}
          value={text}
          placeholder={t("superDuperSecureMessaging.placeholder")}
          aria-label={t("superDuperSecureMessaging.placeholder")}
          className="max-h-[33vh] min-h-9 flex-1 text-[14.5px] leading-snug"
          onChange={setText}
          onKeyDown={(event) => {
            if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              void send();
            }
          }}
        />
        <EmojiButton onPick={(emoji) => insertAtCaret(area.current, text, emoji, setText)} returnFocus={() => area.current?.focus()} />
        <Button variant="ghost" size="icon-sm" className="text-accent" aria-label={t("superDuperSecureMessaging.send")} title={t("superDuperSecureMessaging.send")} disabled={sending || text.trim() === ""} onClick={() => void send()}>
          {sending ? <Spinner size={14} /> : <KeylineIcon icon={Send} className="size-4" />}
        </Button>
      </div>
    </div>
  );
}
