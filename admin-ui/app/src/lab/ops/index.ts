/* What the controls do. Components call these and never the core, so "change
 * the diagram, re-read it, move the selection" lives in one place. */

import type { DiagramStore } from "../store";
import { AddressOps } from "./address";
import { ArrangeOps } from "./arrange";
import { CardOps } from "./cards";
import { DownloadOps } from "./downloads";
import { FileOps } from "./files";
import { RoomOps } from "./room";

export class Ops {
  readonly #cards: CardOps;
  get cards() { return this.#cards; }
  readonly #arrange: ArrangeOps;
  get arrange() { return this.#arrange; }
  readonly #room: RoomOps;
  get room() { return this.#room; }
  readonly #files: FileOps;
  get files() { return this.#files; }
  readonly #downloads: DownloadOps;
  get downloads() { return this.#downloads; }
  readonly #address: AddressOps;
  get address() { return this.#address; }

  constructor(s: DiagramStore) {
    this.#cards = new CardOps(s);
    this.#arrange = new ArrangeOps(s, this.#cards);
    this.#room = new RoomOps(s);
    this.#downloads = new DownloadOps(s);
    this.#files = new FileOps(s, this.#room, this.#downloads);
    this.#room.files = this.#files;
    this.#address = new AddressOps(s, this.#files, this.#room);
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
