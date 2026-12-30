/* LosOS Chat before its client is up: the same card with what this browser
 * knows already, the conversations' names (lib/conversations.ts). Nothing in
 * it moves when the messages come in. */

import { ChatRowLabel, conversationIcon } from "@/components/sidebar-chat-row";
import { Hint } from "@/components/hint";
import { RowButton } from "@/components/ui/row-button";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { useSidebar } from "@/components/ui/sidebar";
import { Ground } from "@/kept/no-page";
import type { Conversation } from "@/lib/conversations";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { useConversations } from "@/lib/use-conversations";
import { cn } from "@/lib/utils";
import { type OpenPlace, useChatPlace } from "./route";
import { ArrowLeft, MessageSquare } from "@keyline-icons/react";

export function Opening() {
  const t = useT();
  const { isMobile } = useSidebar();
  const [{ room }, open] = useChatPlace();
  const names = useConversations();
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <Card className="flex min-h-0 flex-1 overflow-hidden" data-chat-frame="" aria-busy="true">
        {!isMobile && <h1 className="sr-only">{t("chat.list.label")}</h1>}
        {room !== null ? (
          <OpeningRoom name={names.find(({ id }) => id === room)?.name ?? ""} onBack={() => open(null)} />
        ) : isMobile ? (
          <OpeningList names={names} onOpen={open} />
        ) : (
          <NothingOpen />
        )}
      </Card>
    </div>
  );
}

function OpeningRoom({ name, onBack }: { name: string; onBack: () => void }) {
  const t = useT();
  return (
    <section className="flex min-w-0 flex-1 flex-col" aria-label={name}>
      <header className="flex h-14 shrink-0 items-center gap-2 border-b border-hair px-2 sm:px-4">
        <Button variant="ghost" size="icon-sm" className="md:hidden" aria-label={t("chat.back")} onClick={onBack}>
          <KeylineIcon icon={ArrowLeft} className="size-4" />
        </Button>
        {/* The picture comes with the client. */}
        <span className="size-8 shrink-0" />
        <p className="min-w-0 flex-1 truncate text-[14.5px] font-semibold" data-private="">{name}</p>
      </header>
      <Ground className="grid min-h-0 flex-1 place-items-center" />
    </section>
  );
}

/** A phone's first screen of Chat. */
function OpeningList({ names, onOpen }: { names: readonly Conversation[]; onOpen: OpenPlace }) {
  const t = useT();
  return (
    <section aria-label={t("chat.list.label")} className="flex min-h-0 min-w-0 flex-1 flex-col">
      <h1 className="flex h-14 shrink-0 items-center border-b border-hair px-4 text-[15px] font-semibold tracking-tight">{t("chat.list.label")}</h1>
      <ul className="min-h-0 overflow-y-auto p-2">
        {names.map(({ id, name, person }) => (
          <li key={id}>
            <RowButton className="w-full gap-2.5 p-2" onClick={() => onOpen(id)}>
              <ChatRowLabel icon={conversationIcon(person)} name={name} />
            </RowButton>
          </li>
        ))}
      </ul>
      <Ground />
    </section>
  );
}

/** Beside the list, while no conversation is open. */
export function NothingOpen({ me }: { me?: string }) {
  const t = useT();
  const { isMobile } = useSidebar();
  const title = <EmptyTitle>{t("chat.empty.title")}</EmptyTitle>;
  return (
    <section className={cn("min-w-0 flex-1 items-center justify-center p-6", isMobile ? "hidden" : "flex")}>
      <Empty className="border-0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <KeylineIcon icon={MessageSquare} strokeWidth={1.5} aria-hidden="true" />
          </EmptyMedia>
          {me === undefined ? title : <Hint text={t("chat.summary", { id: me })}>{title}</Hint>}
          <EmptyDescription>{t("chat.empty.lead")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    </section>
  );
}
