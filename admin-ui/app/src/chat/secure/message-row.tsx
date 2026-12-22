/* One SDSMM message, drawn like a LosOS Chat room's message row. */

import { PersonAvatar } from "@/components/person";
import { ACCENTS } from "@/lib/api";
import { getLocale, INTL_TAG } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { MarkdownText } from "../markdown-body";
import { hue } from "../model";
import type { SuperDuperMessage } from "./api";

/** The picture a SimpleX name gets: its initials on a colour from its hash. */
export function SuperDuperAvatar({ name, size = "sm" }: { name: string; size?: "sm" | "md" }) {
  return <PersonAvatar aria-hidden person={{ name, displayName: name, picture: null, accent: ACCENTS[hue(name) % ACCENTS.length] }} size={size} />;
}

/** The hour and minute a message was sent, in the reader's language. */
function clock(at: string): string {
  return new Intl.DateTimeFormat(INTL_TAG[getLocale()], { hour: "2-digit", minute: "2-digit" }).format(new Date(at));
}

/** A message with its sender's picture, name and time; a run by one sender shows them once. */
export function SuperDuperMessageRow({ message, grouped, partner }: { message: SuperDuperMessage; grouped: boolean; partner: string }) {
  const t = useT();
  const sender = message.mine ? t("superDuperSecureMessaging.you") : message.from || partner;
  return (
    <div className={cn("group relative flex gap-3 px-4 hover:bg-sunk/60 focus-within:bg-sunk/60", grouped ? "py-0.5" : "pt-3 pb-0.5")} data-message-id={message.id}>
      <div className="w-8 shrink-0">{!grouped && <SuperDuperAvatar name={sender} />}</div>
      <div className="min-w-0 flex-1">
        {!grouped && (
          <p className="flex items-baseline gap-2">
            <span className="text-[13.5px] font-semibold">{sender}</span>
            <time className="text-[11.5px] text-faint tabular-nums" dateTime={message.at}>
              {clock(message.at)}
            </time>
          </p>
        )}
        <MarkdownText text={message.text} me="" />
      </div>
    </div>
  );
}
