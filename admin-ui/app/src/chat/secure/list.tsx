/* The mode's part of the chat sidebar: its conversations and "New secure chat". */

import * as React from "react";
import { createPortal } from "react-dom";
import { MessageSquare, Plus, ShieldLock, Users } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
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
      <section className="mt-3 first:mt-1" aria-label={t("superDuperSecureMessaging.title")}>
        <div className="flex items-center justify-between px-2 pb-1">
          <h2 className="flex min-w-0 items-center gap-1.5 text-[11.5px] font-semibold tracking-wide text-faint uppercase">
            <KeylineIcon icon={ShieldLock} className="size-3.5" aria-hidden="true" />
            <span className="truncate">{t("superDuperSecureMessaging.section")}</span>
          </h2>
          <span className="flex items-center gap-1">
            <Button variant="ghost" size="icon-sm" aria-label={t("superDuperSecureMessaging.newChat")} title={t("superDuperSecureMessaging.newChat")} onClick={() => openDialog("make")}>
              <KeylineIcon icon={Plus} className="size-4" />
            </Button>
          </span>
        </div>
        {unreachable && (
          <p role="status" className="px-2 py-1 text-[12.5px] text-warn">{t("superDuperSecureMessaging.unreachable")}</p>
        )}
        {chats === null ? (
          unreachable ? null : (
          <p className="flex items-center gap-2 px-2 py-1 text-[12.5px] text-muted">
            <Spinner size={14} />
            {t("superDuperSecureMessaging.loading")}
          </p>
          )
        ) : chats.length === 0 ? (
          <p className="px-2 py-1 text-[12.5px] text-faint">{t("superDuperSecureMessaging.noChats")}</p>
        ) : (
          <ul className="flex flex-col gap-0.5">
            {chats.map((chat) => {
              const active = activeRef?.kind === chat.kind && activeRef.id === chat.id;
              return (
                <li key={`${chat.kind}-${chat.id}`}>
                  <button
                    type="button"
                    onClick={() => openSuperDuperConversation({ kind: chat.kind, id: chat.id })}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "flex w-full items-center gap-2.5 rounded-control px-2 py-1.5 text-left",
                      active ? "bg-accent-wash text-accent" : "text-ink hover:bg-sunk",
                    )}
                  >
                    <KeylineIcon icon={chat.kind === "group" ? Users : MessageSquare} className="size-4 shrink-0 text-muted" aria-hidden="true" />
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-[13.5px] font-medium">{chat.name}</span>
                    </span>
                    <KeylineIcon icon={ShieldLock} className="size-3.5 shrink-0 text-ok" aria-hidden="true" />
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </section>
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
