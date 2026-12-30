/* A conversation's threads, as rows under it in the conversation list. */

import * as React from "react";
import { ArrowRight, MessageSquare } from "@keyline-icons/react";
import { type MatrixClient, MatrixEventEvent, type Room } from "matrix-js-sdk";
import { Masked } from "@/components/details";
import { SidebarMenuBadge, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem } from "@/components/ui/sidebar";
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
    <SidebarMenuSubItem>
      <SidebarMenuSubButton isActive={active} onClick={onOpen} aria-current={active ? "page" : undefined}>
        <KeylineIcon icon={MessageSquare} size={14} strokeWidth={1.5} color="currentColor" className="shrink-0" aria-hidden="true" />
        <span className="min-w-0 flex-1 truncate">
          <Masked text={text} still />
        </span>
        <SidebarMenuBadge aria-label={t("chat.thread.replies", { count: thread.count })}>{thread.count}</SidebarMenuBadge>
      </SidebarMenuSubButton>
    </SidebarMenuSubItem>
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
    <SidebarMenuSub aria-label={t("chat.thread.panel")} className="ml-3.5 pl-1.5">
      {shown.map((thread) => (
        <ThreadRow key={thread.id} thread={thread} active={thread.id === current} onOpen={() => onOpen(thread.id)} />
      ))}
      {threads.length > Shown.AtFirst && (
        <SidebarMenuSubItem>
          <SidebarMenuSubButton aria-expanded={all} onClick={() => setAll(!all)}>
            <KeylineIcon icon={ArrowRight} size={14} strokeWidth={1.5} color="currentColor" className={cn("shrink-0 transition-transform duration-200", all && "rotate-90")} aria-hidden="true" />
            <span className="truncate">{all ? t("chat.thread.fewer") : t("chat.thread.all", { count: threads.length })}</span>
          </SidebarMenuSubButton>
        </SidebarMenuSubItem>
      )}
    </SidebarMenuSub>
  );
}
