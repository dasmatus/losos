/* A conversation's threads, as rows under it in the conversation list. */

import * as React from "react";
import { MessageSquare } from "@keyline-icons/react";
import { type MatrixClient, MatrixEventEvent, type Room } from "matrix-js-sdk";
import { Masked } from "@/components/details";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { plainBody, useEmitted } from "./model";
import { type ThreadSummary, useThreads } from "./threads";

/** How many threads a conversation shows before "Show all". */
enum Shown {
  AtFirst = 3,
}

function ThreadRow({ thread, active, onOpen }: { thread: ThreadSummary; active: boolean; onOpen: () => void }) {
  const t = useT();
  // The words arrive later on a device whose messages are still locked.
  useEmitted(thread.root, [MatrixEventEvent.Decrypted]);
  const text = plainBody(thread.root.getContent()) || t("chat.reply.attachment");
  return (
    <li>
      <button
        type="button"
        onClick={onOpen}
        aria-current={active ? "page" : undefined}
        className={cn(
          "flex w-full items-center gap-2 rounded-control px-2 py-1 text-left text-[12.5px]",
          active ? "bg-accent-wash text-accent" : "text-ink hover:bg-sunk",
        )}
      >
        <KeylineIcon icon={MessageSquare} className="size-3.5 shrink-0 text-muted" aria-hidden="true" />
        <span className="min-w-0 flex-1 truncate">
          <Masked text={text} still />
        </span>
        <span className="shrink-0 text-[11.5px] text-muted tabular-nums" aria-label={t("chat.thread.replies", { count: thread.count })}>
          {thread.count}
        </span>
      </button>
    </li>
  );
}

export interface ThreadRowsProps {
  client: MatrixClient;
  room: Room;
  /** The open thread, when it is one of this room's. */
  current: string | null;
  onOpen: (thread: string) => void;
}

export function ThreadRows({ client, room, current, onOpen }: ThreadRowsProps) {
  const t = useT();
  const threads = useThreads(client, room);
  const [all, setAll] = React.useState(false);
  if (threads.length === 0) return null;
  const shown = threads.filter((thread, index) => all || index < Shown.AtFirst || thread.id === current);
  return (
    <ul aria-label={t("chat.thread.panel")} className="mt-0.5 ml-6 flex flex-col gap-0.5 border-l border-line pl-3">
      {shown.map((thread) => (
        <ThreadRow key={thread.id} thread={thread} active={thread.id === current} onOpen={() => onOpen(thread.id)} />
      ))}
      {threads.length > Shown.AtFirst && (
        <li>
          <Button variant="ghost" size="xs" aria-expanded={all} onClick={() => setAll(!all)}>
            {all ? t("chat.thread.fewer") : t("chat.thread.all", { count: threads.length })}
          </Button>
        </li>
      )}
    </ul>
  );
}
