/* The signed-in person's conversations by name, on every page
 * (lib/conversations.ts): the search and the sidebar list them. */

import * as React from "react";
import { getMe, sharedApp } from "./api";
import { type Conversation, conversationsOf, conversationsText, subscribeConversations } from "./conversations";

export function useConversations(): Conversation[] {
  const person = getMe()?.name ?? "";
  const text = React.useSyncExternalStore(subscribeConversations, () => conversationsText(person), () => "");
  return React.useMemo(() => (sharedApp("chat") ? conversationsOf(person) : []), [person, text]);
}
