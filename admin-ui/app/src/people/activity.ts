import { chatSharedRooms } from "@/graph/box/chat";
import { mailWith as exchanged } from "@/graph/box/mail";
import { writtenBy as askWrittenBy } from "@/graph/forum/forum";
import type { MailSummary } from "@/lib/api";
import type { Met } from "./who";

/* What the reader and one person share, app by app. Each answers for the
 * signed-in reader alone: rooms both are in, mail in the reader's own
 * mailbox, and what the person wrote where the whole box can read it. */

/** A chat room both are in. */
export interface SharedRoom {
  id: string;
  name: string | null;
  direct: boolean;
  at: number | null;
  /** The last thing they wrote, which only Chat's own page can read. */
  said?: string | null;
}

/** Something they wrote in LosOS Forum or on their blog. */
export interface Written {
  kind: "topic" | "reply" | "message" | "article";
  title: string;
  excerpt: string;
  url: string;
  /** In seconds. */
  at: number;
}

export async function sharedRooms(met: Met): Promise<SharedRoom[]> {
  if (met.name === null) return [];
  const answer = await chatSharedRooms<{ rooms: SharedRoom[] }>({ with: met.name });
  return answer.rooms;
}

export async function mailWith(met: Met): Promise<MailSummary[]> {
  const address = met.address ?? (met.name === null ? met.emails[0] : undefined);
  if (address === undefined && met.name === null) return [];
  const who = address === undefined ? { person: met.name } : { address };
  const answer = await exchanged<{ messages: MailSummary[] }>(who);
  return answer.messages;
}

export async function writtenBy(met: Pick<Met, "name">): Promise<Written[]> {
  if (met.name === null) return [];
  const answer = await askWrittenBy<unknown>({ name: met.name });
  // Settings draws this too: an answer that is no list must not take it down.
  return Array.isArray(answer) ? (answer as Written[]) : [];
}

/** The rooms Chat's own page knows of, over the ones the box listed: they
 *  carry names, words and people on other servers. Direct chats first. */
export function joinRooms(listed: readonly SharedRoom[], live: readonly SharedRoom[]): SharedRoom[] {
  const rooms = new Map(listed.map((room) => [room.id, room]));
  for (const room of live) {
    const known = rooms.get(room.id);
    rooms.set(room.id, { ...known, ...room, at: Math.max(known?.at ?? 0, room.at ?? 0) || null });
  }
  return [...rooms.values()].sort((a, b) => Number(b.direct) - Number(a.direct) || (b.at ?? 0) - (a.at ?? 0));
}
