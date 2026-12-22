/* LosOS Chat in the palette: the person's conversations, and the people and
 * assistants they can write to. */

import * as React from "react";
import { Message, Users } from "@keyline-icons/react";
import { placeHash } from "@/chat/route";
import { boxPeople } from "@/chat/session";
import { getMe, getTag, sharedApp } from "@/lib/api";
import { type Conversation, conversationsOf, conversationsText, subscribeConversations } from "@/lib/conversations";
import { useT } from "@/lib/i18n-react";
import type { Item } from "./items";

/** Whether the palette opened on the chat page, which lists its own first. */
export function onChatPage(): boolean {
  return window.location.pathname.startsWith("/chat");
}

function useConversations(): Conversation[] {
  const person = getMe()?.name ?? "";
  const text = React.useSyncExternalStore(subscribeConversations, () => conversationsText(person), () => "");
  return React.useMemo(() => (sharedApp("chat") ? conversationsOf(person) : []), [person, text]);
}

async function people(): Promise<Item[]> {
  const list = await boxPeople().catch(() => []);
  return list.map((person) => ({
    id: `person-${person.userId}`,
    group: "people",
    title: person.displayName ?? person.userId,
    detail: person.userId,
    icon: Message,
    target: { kind: "href", href: `/chat/?dm=${encodeURIComponent(person.userId)}` },
  }));
}

/* The chat page resolves the domain from its own session; the address
 * carries only the slug, and chat builds the full id. */
async function assistants(): Promise<Item[]> {
  const tag = await getTag().catch(() => null);
  return (tag?.assistants ?? [])
    .filter((assistant) => assistant.enabled)
    .map((assistant) => ({
      id: `assistant-${assistant.slug}`,
      group: "people",
      title: assistant.display,
      detail: assistant.slug,
      icon: Message,
      target: { kind: "href", href: `/chat/?dm=@tag-${assistant.slug}` },
    }));
}

/** Conversations there are, the people there is none with yet, and everyone,
 *  since a call can go to either. */
export function useChatItems(): { conversations: Item[]; people: Item[]; everyone: Item[] } {
  const t = useT();
  const open = useConversations();
  const [others, setOthers] = React.useState<Item[]>([]);
  React.useEffect(() => {
    let live = true;
    void Promise.all([people(), assistants()]).then((lists) => live && setOthers(lists.flat()));
    return () => {
      live = false;
    };
  }, []);
  const known = new Set(open.flatMap(({ person }) => (person === null ? [] : [`person-${person}`, `assistant-${/^@tag-([^:]+):/.exec(person)?.[1]}`])));
  return {
    conversations: open.map((conversation) => ({
      id: `conversation-${conversation.id}`,
      group: "conversations",
      title: conversation.name,
      detail: conversation.invite ? t("palette.conversation.invite") : conversation.person,
      icon: conversation.person === null ? Users : Message,
      target: { kind: "href", href: `/chat/${placeHash(conversation.id)}` },
    })),
    people: others.filter((item) => !known.has(item.id)),
    everyone: others,
  };
}
