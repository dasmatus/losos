/* The live session's shapes and the one session a page has: who is in the
 * room, how the room was opened, and the slot that holds it. */

import type { Peer } from "./peers";
import type { LiveDiagram } from "./shared";

export interface LiveView {
  state: "connecting" | "live" | "offline";
  readOnly: boolean;
  people: Peer[];
  me: number;
  myAddress: string;
  /** A file from another box: its name, whose it is, and where it lives. */
  from: { name: string; owner: string; box: string } | null;
}

export interface Room {
  file: number;
  share?: string;
  readOnly: boolean;
  from: LiveView["from"];
  /** For a file nothing here has opened yet: the room's text opens it, or
   *  the answer is false and the room is left as it was. */
  opening?: (text: string) => boolean;
}

/** The diagram's live session, while there is one. */
export function live(): LiveDiagram | null {
  return Session.current;
}

export function setLive(l: LiveDiagram | null): void {
  if (Session.current && Session.current !== l) Session.current.stop();
  Session.current = l;
}

/* The one session a page has. A class with a static slot, not a module
 * variable, so the house rule on top-level bindings holds. */
class Session {
  static #current: LiveDiagram | null = null;
  static get current() { return Session.#current; }
  static set current(value: LiveDiagram | null) { Session.#current = value; }
}
