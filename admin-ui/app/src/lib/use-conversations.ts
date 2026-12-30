/* The signed-in person's conversations by name, on every page
 * (lib/conversations.ts): the search and the sidebar list them. */

import * as React from "react";
import { useMe } from "./api";
import { remembered } from "@/offline/remembered";
import { type Conversation, conversationsOf, conversationsText, subscribeConversations } from "./conversations";

export function useConversations(): Conversation[] {
  // Before the box has said who is here, whoever this browser last knew.
  const me = useMe();
  const last = remembered();
  const person = me?.name ?? last?.user ?? "";
  const chat = (me ?? last)?.shared?.includes("chat") === true;
  const text = React.useSyncExternalStore(subscribeConversations, () => conversationsText(person), () => "");
  return React.useMemo(() => (chat ? conversationsOf(person) : []), [chat, person, text]);
}
