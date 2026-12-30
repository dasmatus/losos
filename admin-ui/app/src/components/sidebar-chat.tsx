/* What Chat unfolds to in the sidebar. On the chat page: its own list,
 * with threads, typing and what is unread (chat/list-place.tsx). On every
 * other page: the conversations' names, each a link into Chat. */

import * as React from "react";
import { placeHash } from "@/chat/route";
import { HeldElement } from "@/components/held-element";
import { ChatRowLabel, ChatSection, conversationIcon } from "@/components/sidebar-chat-row";
import { SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, useSidebar } from "@/components/ui/sidebar";
import { useChatList } from "@/lib/chat-list";
import type { Conversation } from "@/lib/conversations";
import { useT } from "@/lib/i18n-react";
import { useSiteLink } from "@/lib/site";
import { useConversations } from "@/lib/use-conversations";

/** The rows under Chat, or null where there is nothing to unfold: before
 *  the first visit, on the rail of another page, and on a phone, where Chat
 *  opens on its list. */
export function useChatRows(chat: boolean, rail: boolean): React.ReactNode {
  const { isMobile } = useSidebar();
  const list = useChatList();
  const names = useConversations();
  if (!chat || isMobile) return null;
  // The box SidebarMenuSub draws, around a list that brings its own markup.
  if (list !== null) return <HeldElement element={list} className={rail ? "w-64" : "mt-0.5 ml-[18px] min-w-0 border-l border-line py-0.5 pl-2"} />;
  return rail || names.length === 0 ? null : <NameRows names={names} />;
}

function NameRows({ names }: { names: readonly Conversation[] }) {
  const t = useT();
  const parts = [
    { title: t("chat.list.invites"), rows: names.filter(({ invite }) => invite) },
    { title: t("chat.list.people"), rows: names.filter(({ invite, person }) => !invite && person !== null) },
    { title: t("chat.list.rooms"), rows: names.filter(({ invite, person }) => !invite && person === null) },
  ].filter(({ rows }) => rows.length > 0);
  return (
    <div className="mt-0.5 ml-[18px] max-h-[50dvh] min-w-0 overflow-x-hidden overflow-y-auto border-l border-line py-0.5 pl-2" data-chat-names="">
      {parts.map(({ title, rows }) => (
        <ChatSection key={title} title={title}>
          <SidebarMenuSub className="mt-0 ml-0 border-l-0 py-0 pl-0">
            {rows.map((row) => (
              <NameRow key={row.id} row={row} />
            ))}
          </SidebarMenuSub>
        </ChatSection>
      ))}
    </div>
  );
}

function NameRow({ row: { id, name, person } }: { row: Conversation }) {
  const link = useSiteLink();
  return (
    <SidebarMenuSubItem>
      <SidebarMenuSubButton render={link(`/chat/${placeHash(id)}`)}>
        <ChatRowLabel icon={conversationIcon(person)} name={name} />
      </SidebarMenuSubButton>
    </SidebarMenuSubItem>
  );
}
