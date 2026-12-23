/* "Call Eva": a person's row, once more per kind of call. */

import { sharedApp } from "@/lib/api";
import { t, template } from "@/lib/i18n";
import { chatWithHref } from "@/lib/intents";
import { Phone, Video } from "@keyline-icons/react";
import type { Item } from "./items";

/** The calls one can start with the people listed. */
export function callItems(people: readonly Item[]): Item[] {
  if (!sharedApp("chat")) return [];
  return people.flatMap((person) => {
    const who = person.id.startsWith("person-") ? person.id.slice("person-".length) : null;
    if (who === null) return [];
    const row = (call: "voice" | "video"): Item => {
      const key = call === "voice" ? "palette.person.call" : "palette.person.video";
      const name = person.title;
      return {
        id: `call-${call}-${who}`,
        group: "people",
        title: t(key, { name }),
        icon: call === "voice" ? Phone : Video,
        words: `${template(key, { name }, "en")} ${person.detail ?? ""} phone ring`,
        target: { kind: "href", href: chatWithHref(who, { call }) },
      };
    };
    return [row("voice"), row("video")];
  });
}
