import * as React from "react";

/* The calls that ring this person, as the box's call service tells every
 * page (GET /calls/api/rings, backend/src/calls/rings.rs). Only a document
 * at /chat/ runs the Matrix client that hears a call's own notification, so
 * the other pages listen here. */

export interface Ring {
  call: string;
  room: string;
  /** The room's name, in a room of more than two. */
  roomName?: string;
  caller: string;
  callerName: string;
  video: boolean;
}

/** A ring that stopped: `missed` when nobody answered or said no. */
export type RingOver = (ring: Ring | undefined, missed: boolean, call: string) => void;

type Said =
  | { type: "rings"; rings: Ring[] }
  | { type: "ring"; ring: Ring }
  | { type: "over"; call: string; missed: boolean };

/** How long the page waits before it dials again. */
enum Wait {
  First = 1000,
  Most = 60_000,
}

class RingWatch {
  rings: readonly Ring[] = [];
  readonly listeners = new Set<() => void>();
  readonly overs = new Set<RingOver>();
  private socket: WebSocket | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private wait: number = Wait.First;
  private users = 0;

  /** Listen while anyone on the page wants to know. */
  readonly use = (): (() => void) => {
    this.users += 1;
    if (this.users === 1) void this.dial();
    return () => {
      this.users -= 1;
      if (this.users > 0) return;
      clearTimeout(this.timer);
      this.socket?.close();
      this.socket = null;
      this.set([]);
    };
  };

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  /** Take a ring off this page at once: it was answered or declined here. */
  drop(call: string): void {
    this.set(this.rings.filter((ring) => ring.call !== call));
  }

  private set(rings: readonly Ring[]): void {
    if (rings.length === 0 && this.rings.length === 0) return;
    this.rings = rings;
    for (const listener of this.listeners) listener();
  }

  private async dial(): Promise<void> {
    // A box without calls answers with the admin page, or with nobody.
    const health = await fetch("/calls/api/health", { credentials: "same-origin" }).catch(() => null);
    const said = health?.ok === true ? await health.text().catch(() => "") : "";
    if (this.users === 0 || this.socket !== null) return;
    if (said !== "ok") {
      if (health === null || health.status >= 500) this.again();
      return;
    }
    const socket = new WebSocket(`${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/calls/api/rings`);
    this.socket = socket;
    socket.onmessage = (event) => this.hear(String(event.data));
    socket.onclose = () => {
      if (this.socket !== socket) return;
      this.socket = null;
      this.again();
    };
  }

  private again(): void {
    if (this.users === 0) return;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.dial(), this.wait);
    this.wait = Math.min(this.wait * 2, Wait.Most);
  }

  private hear(text: string): void {
    let said: Said;
    try {
      said = JSON.parse(text) as Said;
    } catch {
      return;
    }
    if (said.type === "rings") {
      this.wait = Wait.First;
      this.set(said.rings);
    } else if (said.type === "ring") {
      const { ring } = said;
      this.set([...this.rings.filter((other) => other.call !== ring.call), ring]);
    } else if (said.type === "over") {
      const { call, missed } = said;
      const ring = this.rings.find((one) => one.call === call);
      this.drop(call);
      for (const over of this.overs) over(ring, missed, call);
    }
  }
}

const watch = new RingWatch();

/** What rings this person now, first come first. */
export function useRings(): readonly Ring[] {
  React.useEffect(watch.use, []);
  return React.useSyncExternalStore(watch.subscribe, () => watch.rings);
}

/** Hear of every ring that stops, wherever it was answered. */
export function useRingOver(over: RingOver): void {
  const latest = React.useRef(over);
  latest.current = over;
  React.useEffect(() => {
    const tell: RingOver = (...said) => latest.current(...said);
    watch.overs.add(tell);
    const stop = watch.use();
    return () => {
      watch.overs.delete(tell);
      stop();
    };
  }, []);
}

export function dropRing(call: string): void {
  watch.drop(call);
}

/** Say no to a call: it stops ringing on all this person's pages, and the
 *  people in it are told. */
export function declineRing(call: string): void {
  watch.drop(call);
  void fetch("/calls/api/decline", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "same-origin",
    body: JSON.stringify({ call }),
  }).catch(() => undefined);
}
