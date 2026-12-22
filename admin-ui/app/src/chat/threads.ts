/* A room's threads for the conversation list, newest activity first. The
 * list is the spec's GET /rooms/{room}/threads; it is asked for again when a
 * thread in that room gets a reply or loses one, not on every message. */

import * as React from "react";
import { MatrixEvent, Method, type MatrixClient, type Room, RoomEvent } from "matrix-js-sdk";
import { threadRootOf } from "./model";

export interface ThreadSummary {
  id: string;
  root: MatrixEvent;
  count: number;
}

enum Ask {
  AtOnce = 3,
  SettleMs = 400,
  PerRoom = 50,
}

/** Runs a few jobs at a time: every room in the list asks for its threads. */
class Queue {
  private running = 0;
  private readonly waiting: Array<() => void> = [];

  async run<T>(job: () => Promise<T>): Promise<T> {
    if (this.running >= Ask.AtOnce) await new Promise<void>((go) => this.waiting.push(go));
    else this.running += 1;
    try {
      return await job();
    } finally {
      const next = this.waiting.shift();
      if (next === undefined) this.running -= 1;
      else next();
    }
  }
}

const queue = new Queue();

export async function decrypted(client: MatrixClient, raw: object): Promise<MatrixEvent> {
  const event = new MatrixEvent(raw);
  await client.decryptEventIfNeeded(event);
  return event;
}

interface RawThread {
  event_id?: string;
  unsigned?: { "m.relations"?: { "m.thread"?: { count?: number } } };
}

async function load(client: MatrixClient, room: Room): Promise<ThreadSummary[]> {
  const path = `/rooms/${encodeURIComponent(room.roomId)}/threads`;
  const answer = await client.http.authedRequest<{ chunk: RawThread[] }>(Method.Get, path, { limit: String(Ask.PerRoom) }, undefined, {
    prefix: "/_matrix/client/v1",
  });
  const found = await Promise.all(
    answer.chunk.map(async (raw) => {
      const id = raw.event_id ?? "";
      const root = room.findEventById(id) ?? (await decrypted(client, raw));
      return { id, root, count: raw.unsigned?.["m.relations"]?.["m.thread"]?.count ?? 0 };
    }),
  );
  return found.filter((thread) => thread.id !== "" && !thread.root.isRedacted());
}

/** The room's threads; empty until they are known. */
export function useThreads(client: MatrixClient, room: Room): readonly ThreadSummary[] {
  const [threads, setThreads] = React.useState<readonly ThreadSummary[]>([]);
  React.useEffect(() => {
    let live = true;
    let timer: number | undefined;
    // A failed answer keeps the rows there are: the next reply asks again.
    const ask = (): void => {
      void queue
        .run(() => (live ? load(client, room) : Promise.resolve([])))
        .then((list) => live && setThreads(list))
        .catch(() => undefined);
    };
    const soon = (): void => {
      window.clearTimeout(timer);
      timer = window.setTimeout(ask, Ask.SettleMs);
    };
    const onEvent = (event: MatrixEvent): void => {
      if (threadRootOf(event) !== null) soon();
    };
    ask();
    room.on(RoomEvent.Timeline, onEvent);
    room.on(RoomEvent.LocalEchoUpdated, onEvent);
    // A redacted event no longer says which thread it was in.
    room.on(RoomEvent.Redaction, soon);
    return () => {
      live = false;
      window.clearTimeout(timer);
      room.off(RoomEvent.Timeline, onEvent);
      room.off(RoomEvent.LocalEchoUpdated, onEvent);
      room.off(RoomEvent.Redaction, soon);
    };
  }, [client, room]);
  return threads;
}
