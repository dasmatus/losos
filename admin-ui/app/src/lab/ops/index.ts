/* What the controls do. Components call these and never the core, so "change
 * the diagram, re-read it, move the selection" lives in one place. */

import type { DiagramStore } from "../store";
import { ArrangeOps } from "./arrange";
import { CardOps } from "./cards";
import { FileOps } from "./files";
import { RoomOps } from "./room";

export class Ops {
  readonly cards: CardOps;
  readonly arrange: ArrangeOps;
  readonly room: RoomOps;
  readonly files: FileOps;

  constructor(s: DiagramStore) {
    this.cards = new CardOps(s);
    this.arrange = new ArrangeOps(s, this.cards);
    this.room = new RoomOps(s);
    this.files = new FileOps(s, this.room);
    this.room.load = (text, name) => this.files.load(text, name);
  }
}

let current: Ops | null = null;

export function setOps(o: Ops): void {
  current = o;
}

export function ops(): Ops {
  if (current === null) throw new Error("the Diagrams operations are not loaded yet");
  return current;
}
