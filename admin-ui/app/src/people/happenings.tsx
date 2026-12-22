import { Masked } from "@/components/details";
import type { Loaded } from "@/home/load";
import type { MailSummary } from "@/lib/api";
import type { useT } from "@/lib/i18n-react";
import type { Happening } from "./activity-list";
import type { SharedRoom, Written } from "./activity";

type T = ReturnType<typeof useT>;

/* What the apps answered, as lines of the card. Chat and Mail take a page
 * load on purpose: both read where to go from the address as they start. */

export function mapLoaded<A, B>(loaded: Loaded<A>, change: (value: A) => B): Loaded<B> {
  return loaded.state === "ready" ? { state: "ready", value: change(loaded.value) } : loaded;
}

export function roomLines(rooms: readonly SharedRoom[], t: T): Happening[] {
  return rooms.map((room) => ({
    key: room.id,
    href: `/chat/#/room/${encodeURIComponent(room.id)}`,
    title: room.direct ? t("profile.card.direct") : (room.name ?? t("shell.nav.chat")),
    ...(room.said === undefined ? {} : { detail: <Masked text={room.said} still /> }),
    at: room.at,
  }));
}

export function mailLines(messages: readonly MailSummary[], t: T): Happening[] {
  return messages.map((mail) => ({
    key: mail.id,
    href: `/mail?message=${encodeURIComponent(mail.id)}`,
    title: mail.subject || t("mail.noSubject"),
    detail: mail.pgp === "encrypted" ? t("mail.pgp.list.encrypted") : <Masked text={mail.preview} still />,
    at: Date.parse(mail.receivedAt),
  }));
}

export function writtenLines(items: readonly Written[], t: T): Happening[] {
  return items.map((item) => ({
    key: item.url,
    href: item.url,
    title: item.title,
    detail: [t(`profile.card.wrote.${item.kind}`), item.excerpt].filter((part) => part !== "").join(" · "),
    at: item.at * 1000,
  }));
}
