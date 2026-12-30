/* The mode's part of the chat sidebar: its conversations and "New secure chat". */

import * as React from "react";
import { createPortal } from "react-dom";
import { Plus, ShieldLock } from "@keyline-icons/react";
import { ChatRowLabel, ChatSection } from "@/components/sidebar-chat-row";
import { SidebarMenuSubButton, SidebarMenuSubItem } from "@/components/ui/sidebar";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { ListAction } from "../list-action";
import { superDuperSecureApi, useSuperDuperSecure, type SuperDuperChat, type SuperDuperRef } from "./api";
import { SuperDuperDialog, type DialogTab } from "./dialog";
import { openSuperDuperConversation, useSuperDuperRoute } from "./route";

/** How often the list asks SimpleX again. */
enum Refresh {
  EveryMs = 15000,
}

export function SuperDuperSecureList({ current = null }: { current?: SuperDuperRef | null }) {
  const t = useT();
  const suggestions = useSuperDuperSecure();
  const route = useSuperDuperRoute();
  const [chats, setChats] = React.useState<SuperDuperChat[] | null>(null);
  const [reloadKey, setReloadKey] = React.useState(0);
  const [unreachable, setUnreachable] = React.useState(false);
  const [dialogOpen, setDialogOpen] = React.useState(false);
  const [dialogTab, setDialogTab] = React.useState<DialogTab>("make");
  const [dialogLink, setDialogLink] = React.useState("");
  const on = suggestions !== null;
  const activeRef = current ?? (route?.type === "conversation" ? { kind: route.kind, id: route.id } : null);

  // Refreshed on a timer: a contact appears once the other side accepts.
  React.useEffect(() => {
    if (!on) return;
    let live = true;
    const load = (): void => {
      superDuperSecureApi
        .chats()
        .then((list) => {
          if (!live) return;
          setChats(list);
          setUnreachable(false);
        })
        .catch(() => {
          if (live) setUnreachable(true);
        });
    };
    load();
    const timer = window.setInterval(load, Refresh.EveryMs);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, [on, reloadKey]);

  React.useEffect(() => {
    if (route?.type !== "join") return;
    setDialogTab("use");
    setDialogLink(route.link);
    setDialogOpen(true);
  }, [route]);

  if (suggestions === null) return null;

  const openDialog = (tab: DialogTab): void => {
    setDialogTab(tab);
    setDialogLink("");
    setDialogOpen(true);
  };

  return (
    <>
      <ChatSection
        title={t("superDuperSecureMessaging.section")}
        action={<ListAction icon={Plus} label={t("superDuperSecureMessaging.newChat")} onClick={() => openDialog("make")} />}
      >
        {unreachable && (
          <p role="status" className="px-2 py-1 text-[12.5px] text-warn">{t("superDuperSecureMessaging.unreachable")}</p>
        )}
        {chats === null && !unreachable && (
          <p className="flex items-center gap-2 px-2 py-1 text-[12.5px] text-muted">
            <Spinner size={14} />
            {t("superDuperSecureMessaging.loading")}
          </p>
        )}
        <ul className="flex min-w-0 flex-col gap-0.5">
          {(chats ?? []).map((chat) => {
            const active = activeRef?.kind === chat.kind && activeRef.id === chat.id;
            return (
              <SidebarMenuSubItem key={`${chat.kind}-${chat.id}`}>
                <SidebarMenuSubButton isActive={active} aria-current={active ? "page" : undefined} onClick={() => openSuperDuperConversation({ kind: chat.kind, id: chat.id })}>
                  <ChatRowLabel icon={ShieldLock} name={chat.name} active={active} />
                </SidebarMenuSubButton>
              </SidebarMenuSubItem>
            );
          })}
        </ul>
      </ChatSection>
      {/* On the page: the list itself is away while its fold is shut. */}
      {createPortal(
        <SuperDuperDialog
          open={dialogOpen}
          onOpenChange={setDialogOpen}
          tab={dialogTab}
          onTabChange={setDialogTab}
          initialLink={dialogLink}
          onConnected={() => {
            setDialogOpen(false);
            setReloadKey((n) => n + 1);
          }}
          onRefresh={() => setReloadKey((n) => n + 1)}
        />,
        document.body,
      )}
    </>
  );
}
