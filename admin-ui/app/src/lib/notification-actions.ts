import { handbookHref, type HandbookEntry } from "@/lib/handbook";

/* What can be done from a notification: one or two links, each drawn as an
 * icon on the toast and again on its entry under the bell
 * (components/notification-actions.tsx). They are addresses on this box, not
 * callbacks, so an entry read back tomorrow still knows where to go. */

export type NotificationActionKind = "open" | "reply" | "call" | "video" | "help";

export interface NotificationAction {
  kind: NotificationActionKind;
  /** A path on this origin. */
  href: string;
  /** Beside the page rather than in its place. */
  newTab?: boolean;
}

const kinds: ReadonlySet<unknown> = new Set<NotificationActionKind>(["open", "reply", "call", "video", "help"]);

/** The handbook page an error leads to. */
export function helpAction(entry: HandbookEntry): NotificationAction {
  return { kind: "help", href: handbookHref(entry), newTab: true };
}

/** An address on this origin: no scheme, and no `//host` that would leave it. */
function onThisBox(href: string): boolean {
  try {
    return href.startsWith("/") && new URL(href, "http://box.invalid").host === "box.invalid";
  } catch {
    return false;
  }
}

/** Actions as they were stored, without any that is not a plain path here. */
export function readActions(value: unknown): NotificationAction[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap((raw: unknown): NotificationAction[] => {
    if (typeof raw !== "object" || raw === null) return [];
    const { kind, href, newTab } = raw as Record<string, unknown>;
    if (!kinds.has(kind) || typeof href !== "string" || !onThisBox(href)) return [];
    return [{ kind: kind as NotificationActionKind, href, ...(newTab === true ? { newTab } : {}) }];
  });
}
