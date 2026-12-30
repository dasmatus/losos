/* The shared text of a file, joined before the page that edits it is drawn,
 * so the page opens with its text in it. There is one room for a file, held
 * by the editor on it; one that nobody takes up is left again. */
import * as React from "react";
import { WebsocketProvider } from "y-websocket";
import * as Y from "yjs";
import { collab } from "./api";

export type Connection = "connecting" | "live" | "offline";

enum Stay {
  /** How long the text may take before the page is drawn without it. */
  PatienceMs = 5000,
  /** How long a room waits for an editor. */
  UnclaimedMs = 15_000,
}

const rooms = new Map<string, Room>();

export class Room {
  readonly #doc = new Y.Doc();
  readonly #provider: WebsocketProvider;
  readonly #ready: Promise<void>;
  readonly #key: string;
  #connection: Connection = "connecting";
  #holders = 0;
  #leaving: ReturnType<typeof setTimeout>;

  constructor(key: string, file: number, share?: string) {
    this.#key = key;
    this.#provider = new WebsocketProvider(collab.server(), "ws", this.#doc, {
      params: collab.params(file, share),
      // One room name for every file: the file is in the parameters, so
      // tabs must not pass updates to each other by the room's name.
      disableBc: true,
    });
    this.#ready = new Promise((settle) => {
      const patience = setTimeout(settle, Stay.PatienceMs);
      this.follow((now) => {
        this.#connection = now;
        if (now === "connecting") return;
        clearTimeout(patience);
        settle();
      });
    });
    this.#leaving = setTimeout(() => this.#leave(), Stay.UnclaimedMs);
  }

  get doc(): Y.Doc {
    return this.#doc;
  }

  get provider(): WebsocketProvider {
    return this.#provider;
  }

  /** Settles with the text, or with word that it cannot be had now. */
  get ready(): Promise<void> {
    return this.#ready;
  }

  get connection(): Connection {
    return this.#connection;
  }

  /** Tells how the line to the box stands, each time that changes. */
  follow(tell: (now: Connection) => void): () => void {
    const status = ({ status: now }: { status: string }) => {
      if (now !== "connected") tell(now === "connecting" ? "connecting" : "offline");
    };
    const sync = (synced: boolean) => {
      if (synced) tell("live");
    };
    const closed = () => tell("offline");
    this.#provider.on("status", status);
    this.#provider.on("sync", sync);
    this.#provider.on("connection-close", closed);
    return () => {
      this.#provider.off("status", status);
      this.#provider.off("sync", sync);
      this.#provider.off("connection-close", closed);
    };
  }

  /** Keep the room open until the returned function is called. */
  hold(): () => void {
    clearTimeout(this.#leaving);
    this.#holders += 1;
    return () => {
      this.#holders -= 1;
      // Held again at once when React runs an effect twice.
      if (this.#holders === 0) this.#leaving = setTimeout(() => this.#leave(), 0);
    };
  }

  #leave(): void {
    if (rooms.get(this.#key) === this) rooms.delete(this.#key);
    this.#provider.destroy();
    this.#doc.destroy();
  }
}

/** Join the room of a file, or the one already joined. */
export function joinRoom(file: number, share?: string): Room {
  const key = `${file} ${share ?? ""}`;
  const known = rooms.get(key);
  if (known !== undefined) return known;
  const room = new Room(key, file, share);
  rooms.set(key, room);
  return room;
}

/** The room a page edits in; the page is drawn once its text is there. */
export function useRoom(file: number, share?: string): Room {
  const room = joinRoom(file, share);
  React.use(room.ready);
  React.useEffect(() => room.hold(), [room]);
  return room;
}

/** The file's text, under the name the box gives it too (room.rs, TEXT). */
export function textOf(room: Room): Y.Text {
  return room.doc.getText("content");
}
