/* One SimpleX conversation: its messages, polled, and the box to write in. */

import * as React from "react";
import { ArrowLeft, ShieldLock, Send } from "@keyline-icons/react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Spinner } from "@/components/ui/spinner";
import { Textarea } from "@/components/ui/textarea";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { superDuperSecureApi, type SuperDuperMessage, type SuperDuperRef } from "./api";

function mergeMessages(current: SuperDuperMessage[], incoming: SuperDuperMessage[]): SuperDuperMessage[] {
  const byId = new Map<number, SuperDuperMessage>();
  for (const message of current) byId.set(message.id, message);
  for (const message of incoming) byId.set(message.id, message);
  return [...byId.values()].sort((a, b) => a.id - b.id);
}

export function SuperDuperConversation({ chatRef, onBack }: { chatRef: SuperDuperRef; onBack?: () => void }) {
  const t = useT();
  const [messages, setMessages] = React.useState<SuperDuperMessage[]>([]);
  const [draft, setDraft] = React.useState("");
  const [sending, setSending] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const lastId = React.useRef<number | null>(null);
  const kind = chatRef.kind;
  const id = chatRef.id;
  const [name, setName] = React.useState("");

  React.useEffect(() => {
    let live = true;
    superDuperSecureApi
      .chats()
      .then((chats) => {
        if (live) setName(chats.find((c) => c.kind === kind && c.id === id)?.name ?? "");
      })
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [kind, id]);

  React.useEffect(() => {
    setMessages([]);
    lastId.current = null;
    setFailed(false);
  }, [kind, id]);

  React.useEffect(() => {
    let live = true;
    let polling = false;
    const poll = async (): Promise<void> => {
      if (polling) return;
      polling = true;
      try {
        const incoming = await superDuperSecureApi.messages(kind, id, lastId.current);
        if (!live) return;
        if (incoming.length > 0) {
          setMessages((current) => mergeMessages(current, incoming));
          const highest = Math.max(...incoming.map((message) => message.id), lastId.current ?? -1);
          lastId.current = highest;
        }
        setFailed(false);
      } catch {
        if (live) setFailed(true);
      } finally {
        polling = false;
      }
    };
    void poll();
    const timer = window.setInterval(() => void poll(), 3000);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, [kind, id]);

  const send = async (): Promise<void> => {
    const text = draft.trim();
    if (text === "" || sending) return;
    setSending(true);
    setFailed(false);
    try {
      const sent = await superDuperSecureApi.send(kind, id, text);
      setDraft("");
      if (sent !== null) {
        setMessages((current) => mergeMessages(current, [sent]));
        lastId.current = Math.max(lastId.current ?? -1, sent.id);
      }
    } catch {
      setFailed(true);
    } finally {
      setSending(false);
    }
  };

  return (
    <section className="flex min-w-0 flex-1 flex-col" aria-label={t("superDuperSecureMessaging.title")}>
      <header className="flex h-14 shrink-0 items-center gap-2 border-b border-hair px-2 sm:px-4">
        {onBack !== undefined && (
          <Button variant="ghost" size="icon-sm" className="md:hidden" aria-label={t("chat.back")} onClick={onBack}>
            <KeylineIcon icon={ArrowLeft} className="size-4" />
          </Button>
        )}
        <KeylineIcon icon={ShieldLock} className="size-4 text-accent" aria-hidden="true" />
        <div className="min-w-0 flex-1">
          <p className="truncate text-[14.5px] font-semibold">{name || t("superDuperSecureMessaging.title")}</p>
        </div>
        <Badge variant="local">{t("superDuperSecureMessaging.badge")}</Badge>
      </header>
      <p className="shrink-0 border-b border-hair px-4 py-2 text-[12px] leading-snug text-muted">{t("superDuperSecureMessaging.guarantees")}</p>
      <ScrollArea className="min-h-0 flex-1 py-3">
        {messages.length === 0 ? (
          <Empty className="m-4 border-0">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <KeylineIcon icon={ShieldLock} strokeWidth={1.5} aria-hidden="true" />
              </EmptyMedia>
              <EmptyTitle>{t("superDuperSecureMessaging.emptyTitle")}</EmptyTitle>
              <EmptyDescription>{t("superDuperSecureMessaging.emptyLead")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        ) : (
          messages.map((message, index) => {
            const previous = messages[index - 1];
            const grouped = previous !== undefined && previous.mine === message.mine && (previous.from ?? "") === (message.from ?? "");
            const sender = message.mine ? t("superDuperSecureMessaging.you") : message.from || name;
            return (
              <div key={message.id} className={cn("group flex gap-3 px-4 hover:bg-sunk/60", grouped ? "py-0.5" : "pt-3 pb-0.5")}>
                <div className="w-8 shrink-0" />
                <div className="min-w-0 flex-1">
                  {sender.trim() !== "" && !grouped && (
                    <p className={cn("text-[13.5px] font-semibold", message.mine && "text-accent")}>{sender}</p>
                  )}
                  <p className="text-[14.5px] leading-snug whitespace-pre-wrap break-words">{message.text}</p>
                </div>
              </div>
            );
          })
        )}
      </ScrollArea>
      {failed && <p className="px-4 pb-1 text-[12px] text-crit">{t("superDuperSecureMessaging.failed")}</p>}
      <div className="border-t border-line bg-surface px-3 pt-2 pb-3">
        <div className="flex items-end gap-1">
          <Textarea
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            placeholder={t("superDuperSecureMessaging.placeholder")}
            aria-label={t("superDuperSecureMessaging.placeholder")}
            className="max-h-[33vh] min-h-9 flex-1 resize-none bg-ground text-[14.5px] leading-snug"
            onKeyDown={(event) => {
              if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
                event.preventDefault();
                void send();
              }
            }}
          />
          <Button variant="ghost" size="icon-sm" className="text-accent" aria-label={t("superDuperSecureMessaging.send")} title={t("superDuperSecureMessaging.send")} disabled={sending || draft.trim() === ""} onClick={() => void send()}>
            {sending ? <Spinner size={14} /> : <KeylineIcon icon={Send} className="size-4" />}
          </Button>
        </div>
      </div>
    </section>
  );
}
