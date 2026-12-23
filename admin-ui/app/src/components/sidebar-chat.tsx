/* What Chat unfolds to in the sidebar. On the chat page: its own list,
 * with threads, typing and what is unread (chat/list-place.tsx). On every
 * other page: the conversations' names, each a link into Chat. */

import * as React from "react";
import { Message, Users } from "@keyline-icons/react";
import { placeHash } from "@/chat/route";
import { HeldElement } from "@/components/held-element";
import { SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, useSidebar } from "@/components/ui/sidebar";
import { useChatList } from "@/lib/chat-list";
import type { Conversation } from "@/lib/conversations";
import { KeylineIcon } from "@/lib/icon";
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
  if (list !== null) return <HeldElement element={list} className={rail ? "w-64" : "ml-[18px] border-l border-line"} />;
  return rail || names.length === 0 ? null : <NameRows names={names} />;
}

function NameRows({ names }: { names: readonly Conversation[] }) {
  const link = useSiteLink();
  return (
    <SidebarMenuSub className="max-h-[50dvh] overflow-x-hidden overflow-y-auto" data-chat-names="">
      {names.map(({ id, name, person }) => (
        <SidebarMenuSubItem key={id}>
          <SidebarMenuSubButton render={link(`/chat/${placeHash(id)}`)}>
            <KeylineIcon icon={person === null ? Users : Message} size={14} strokeWidth={1.5} color="currentColor" className="shrink-0" aria-hidden="true" />
            <span className="truncate" data-private="">{name}</span>
          </SidebarMenuSubButton>
        </SidebarMenuSubItem>
      ))}
    </SidebarMenuSub>
  );
}
