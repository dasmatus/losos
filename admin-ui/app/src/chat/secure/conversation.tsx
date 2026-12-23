/* One SimpleX conversation, drawn with LosOS Chat's own room parts:
 * header, message rows and composer. Messages are polled. */

import * as React from "react";
import { ArrowLeft, ShieldLock } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Hint } from "@/components/hint";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { useStickToBottom } from "../timeline";
import { superDuperSecureApi, type SuperDuperMessage, type SuperDuperRef } from "./api";
import { SuperDuperComposer } from "./composer";
import { SuperDuperAvatar, SuperDuperMessageRow } from "./message-row";

function mergeMessages(current: SuperDuperMessage[], incoming: SuperDuperMessage[]): SuperDuperMessage[] {
  const byId = new Map<number, SuperDuperMessage>();
  for (const message of current) byId.set(message.id, message);
  for (const message of incoming) byId.set(message.id, message);
  return [...byId.values()].sort((a, b) => a.id - b.id);
}

export function SuperDuperConversation({ chatRef, onBack }: { chatRef: SuperDuperRef; onBack?: () => void }) {
  const t = useT();
  const [messages, setMessages] = React.useState<SuperDuperMessage[]>([]);
  const [failed, setFailed] = React.useState(false);
  const lastId = React.useRef<number | null>(null);
  const kind = chatRef.kind;
  const id = chatRef.id;
  const [name, setName] = React.useState("");
  const title = name || t("superDuperSecureMessaging.title");
  const box = React.useRef<HTMLDivElement>(null);
  useStickToBottom(box, [messages.length, kind, id]);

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

  const send = async (text: string): Promise<boolean> => {
    setFailed(false);
    try {
      const sent = await superDuperSecureApi.send(kind, id, text);
      if (sent !== null) setMessages((current) => mergeMessages(current, [sent]));
      return true;
    } catch {
      setFailed(true);
      return false;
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
        <SuperDuperAvatar name={title} />
        <p className="flex min-w-0 flex-1 items-center gap-1.5 truncate text-[14.5px] font-semibold">
          {title}
          <Hint text={t("superDuperSecureMessaging.guarantees")}>
            <span aria-label={t("superDuperSecureMessaging.title")} data-sdsmm-guarantees>
              <KeylineIcon icon={ShieldLock} className="size-3.5 text-accent" />
            </span>
          </Hint>
        </p>
      </header>
      <div ref={box} className="min-h-0 flex-1 overflow-y-auto pt-3 pb-8" role="log" aria-live="polite" aria-label={t("chat.timeline.label")}>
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
            return <SuperDuperMessageRow key={message.id} message={message} grouped={grouped} partner={name} />;
          })
        )}
      </div>
      {failed && <p className="px-4 pb-1 text-[12px] text-crit">{t("superDuperSecureMessaging.failed")}</p>}
      <SuperDuperComposer onSend={send} />
    </section>
  );
}
