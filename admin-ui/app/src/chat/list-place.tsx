/* Where LosOS Chat's conversations are: under Chat in the sidebar beside
 * the page, or on the page itself on a phone, whose sidebar is a sheet. */

import * as React from "react";
import { createPortal } from "react-dom";
import { HeldElement } from "@/components/held-element";
import { useSidebar } from "@/components/ui/sidebar";
import { offerChatList } from "@/lib/chat-list";

export function ListPlace({ children }: { children: React.ReactNode }) {
  const { isMobile } = useSidebar();
  const [element] = React.useState(() => document.createElement("div"));
  element.className = isMobile ? "flex min-h-0 flex-1 flex-col" : "max-h-[50dvh] min-w-0 overflow-x-hidden overflow-y-auto";
  React.useEffect(() => {
    if (isMobile) return;
    offerChatList(element);
    return () => offerChatList(null);
  }, [element, isMobile]);
  return (
    <>
      {isMobile && <HeldElement element={element} className="flex min-h-0 flex-1 flex-col" />}
      {createPortal(children, element)}
    </>
  );
}
