/* One Matrix client per browser. LosOS Chat's client keeps its device's
 * keys in IndexedDB, and two running at once break them, so before a page
 * answers a call in a frame of its own (calls/answer-frame.tsx) the open
 * chat tabs let go of theirs, and sign in again once the call is over.
 *
 * The answering page holds a Web Lock for as long as the call lasts. A chat
 * tab waits for it before it signs in, so a page that goes away frees them
 * by itself. This file stays free of matrix-js-sdk: every page loads it. */

enum Name {
  Lock = "losos-chat-answer",
  Channel = "losos-chat-answer",
}

/** Milliseconds a chat tab gets to say it is there, and then to let go. */
enum Within {
  Reply = 700,
  LetGo = 5000,
}

type Said = { kind: "ask"; id: string } | { kind: "seen" | "free" | "busy"; id: string };

export class Handover {
  /** This document is the answering frame: the call is its own. */
  static #own = false;
  static get own() { return Handover.#own; }
  static set own(value: boolean) { Handover.#own = value; }
  /** Whether this chat tab is in a call it cannot let go of. */
  static #busy: () => boolean = () => false;
  static get busy() { return Handover.#busy; }
  static set busy(value: () => boolean) { Handover.#busy = value; }

  private static channel(): BroadcastChannel {
    return new BroadcastChannel(Name.Channel);
  }

  /** Resolves when no page is in a call it answered: chat may sign in. */
  static async free(): Promise<void> {
    if (Handover.#own || !("locks" in navigator)) return;
    await navigator.locks.request(Name.Lock, { mode: "shared" }, () => undefined);
  }

  /** Take the call to this page; the release, or null when this person is in
   *  another call somewhere in this browser. */
  static async take(): Promise<(() => void) | null> {
    const held = Promise.withResolvers<void>();
    const got = Promise.withResolvers<boolean>();
    void navigator.locks.request(Name.Lock, { ifAvailable: true }, (lock) => {
      got.resolve(lock !== null);
      return lock === null ? undefined : held.promise;
    });
    if (!(await got.promise)) return null;
    if (await Handover.ask()) return held.resolve;
    held.resolve();
    return null;
  }

  /** Ask the open chat tabs to let go; false when one is in a call. A tab
   *  that is there says so at once and then takes the time it needs. */
  private static ask(): Promise<boolean> {
    const channel = Handover.channel();
    const id = crypto.randomUUID();
    let waiting = 0;
    return new Promise<boolean>((resolve) => {
      const done = (free: boolean): void => {
        for (const timer of timers) clearTimeout(timer);
        channel.close();
        resolve(free);
      };
      const timers = [setTimeout(() => waiting === 0 && done(true), Within.Reply), setTimeout(() => done(true), Within.LetGo)];
      channel.onmessage = ({ data }: MessageEvent<Said>) => {
        if (data.id !== id || data.kind === "ask") return;
        if (data.kind === "busy") done(false);
        else if (data.kind === "seen") waiting += 1;
        else if ((waiting -= 1) === 0) done(true);
      };
      channel.postMessage({ kind: "ask", id } satisfies Said);
    });
  }

  /** In a chat tab: let go when another page asks. */
  static listen(letGo: () => Promise<void>): () => void {
    if (Handover.#own || typeof BroadcastChannel === "undefined") return () => undefined;
    const channel = Handover.channel();
    channel.onmessage = ({ data }: MessageEvent<Said>) => {
      if (data.kind !== "ask") return;
      const say = (kind: "seen" | "free" | "busy"): void => channel.postMessage({ kind, id: data.id } satisfies Said);
      if (Handover.#busy()) return say("busy");
      say("seen");
      void letGo().finally(() => say("free"));
    };
    return () => channel.close();
  }
}
