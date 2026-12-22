import type { NotificationAction } from "@/lib/notification-actions";
import { chatWithHref } from "@/lib/intents";
import { recordNotification } from "@/lib/notification-center";
import type { useT } from "@/lib/i18n-react";
import type { Ring } from "./rings";

/** The room a ring came from, in LosOS Chat. */
const roomHref = (room: string): string => `/chat/#/room/${encodeURIComponent(room)}`;

/** A call nobody took, under the bell: with a direct caller to ring back,
 *  and the room to open. Every tab hears of it; it is listed once. */
export function recordMissed(ring: Ring, t: ReturnType<typeof useT>): void {
  const direct = ring.roomName === undefined;
  const back: NotificationAction = {
    kind: ring.video ? "video" : "call",
    href: chatWithHref(ring.caller, { call: ring.video ? "video" : "voice" }),
  };
  recordNotification({
    id: `call-${ring.call}`,
    title: t("calls.missed"),
    description: direct ? ring.callerName : t("calls.missedIn", { name: ring.callerName, room: ring.roomName ?? "" }),
    source: "person",
    actions: [...(direct ? [back] : []), { kind: direct ? "reply" : "open", href: roomHref(ring.room) }],
  });
}
