/* LosOS Chat's conversation list in the sidebar. The chat page alone can
 * read the conversations, so it draws them into an element of its own and
 * offers that here; the sidebar puts it under Chat (sidebar-chat.tsx). */

import * as React from "react";

let offered: HTMLElement | null = null;
const listeners = new Set<() => void>();

/** The chat page's list, or null once the page is gone or draws it itself. */
export function offerChatList(element: HTMLElement | null): void {
  if (offered === element) return;
  offered = element;
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useChatList(): HTMLElement | null {
  return React.useSyncExternalStore(subscribe, () => offered, () => null);
}
