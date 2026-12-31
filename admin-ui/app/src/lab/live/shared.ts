/* Editing a diagram together, in its LosOS Cloud file's room
 * (backend/src/cloud/collab/): the room holds the .canvas text as one Yjs
 * text and writes it back to the file after the last change. The core stays
 * the one model: a change made here goes into the text as line edits
 * (line-edits.ts), anyone else's change comes back through `sync`, which
 * also puts back a comma a merge lost. When a merge leaves the text unlike
 * what the core writes, the lowest writer writes the core's text back, so
 * every copy settles on the same file. Pointers and picks go in awareness. */

import { WebsocketProvider } from "y-websocket";
import * as Y from "yjs";
import type { PresenceUser } from "@/cloud/collab/cursors";
import { t } from "@/lib/i18n";
import { roomServer } from "../canvas/cloud";
import { isErr, type Snap } from "../core";
import type { DiagramStore } from "../store";
import { type LiveView, type Room, setLive } from "./session";
import { lineEdits } from "./line-edits";
import { readPeers } from "./peers";

/** The shared text's name (the box's room.rs), and the two origins: a change
 *  made here, which undo takes back, and the settling rewrite, which it leaves. */
enum Origin {
  Text = "content",
  Local = "diagrams",
  Tidy = "diagrams-tidy",
}

export class LiveDiagram {
  private readonly doc = new Y.Doc();
  private readonly text = this.doc.getText(Origin.Text);
  private readonly provider: WebsocketProvider;
  private readonly undo: Y.UndoManager;
  /** The export the core and the shared text last agreed on. */
  private synced = "";
  private seenSnap: Snap | null = null;
  private seenSel: unknown = null;
  private joined = false;
  private busy = false;
  private warned = false;
  private settle = 0;
  private pointerAt = 0;
  private readonly off: () => void;
  readonly #file: number;
  get file() { return this.#file; }

  constructor(
    private readonly s: DiagramStore,
    private readonly room: Room,
    me: PresenceUser,
  ) {
    this.#file = room.file;
    const params: Record<string, string> = { file: String(room.file), ...(room.share === undefined ? {} : { share: room.share }) };
    // One room name for every file: tabs must not pass updates by its name.
    this.provider = new WebsocketProvider(roomServer(), "ws", this.doc, { params, disableBc: true });
    const aw = this.provider.awareness;
    aw.setLocalState({ user: me, pointer: null, sel: [], write: !room.readOnly });
    this.undo = new Y.UndoManager(this.text, { trackedOrigins: new Set([Origin.Local]), captureTimeout: 600 });
    s.live = { state: "connecting", readOnly: room.readOnly, people: [], me: this.doc.clientID, myAddress: me.address, from: room.from };
    this.provider.on("status", ({ status }: { status: string }) => {
      if (status !== "connected") this.view({ state: status === "connecting" && !this.joined ? "connecting" : "offline" });
    });
    this.provider.on("sync", (synced: boolean) => this.onSync(synced));
    this.text.observe((_, tr) => {
      if (tr.origin !== Origin.Local && tr.origin !== Origin.Tidy && this.joined) this.pull();
    });
    aw.on("change", () => this.view({ people: readPeers(aw.getStates() as Map<number, Record<string, unknown>>) }));
    this.off = s.on("model", () => this.push());
  }

  private onSync(synced: boolean): void {
    if (!synced) return;
    this.view({ state: "live" });
    if (this.joined) return;
    const opening = this.room.opening;
    // Text that is no diagram stays as it is: whatever is on this canvas
    // belongs to another file, so this page leaves the room instead.
    if (opening && !this.agree(() => opening(this.text.toString()))) {
      setLive(null);
      return;
    }
    this.joined = true;
    if (opening) return;
    if (this.text.length === 0) this.write(this.s.core.export().text, Origin.Local);
    else this.pull();
  }

  private view(patch: Partial<LiveView>): void {
    if (!this.s.live) return;
    this.s.live = { ...this.s.live, ...patch };
    this.s.emit("people");
  }

  /** Runs `change` without echoing it, then notes what the core writes now. */
  private agree(change: () => boolean): boolean {
    this.busy = true;
    let ok = false;
    try {
      ok = change();
    } finally {
      this.busy = false;
    }
    if (!ok) {
      this.tidyLater(1500);
      return false;
    }
    this.synced = this.s.core.export().text;
    this.seenSnap = this.s.snap;
    if (this.synced !== this.text.toString()) this.tidyLater(400);
    return true;
  }

  /** The whole shared text into the core. */
  private pull(): void {
    const text = this.text.toString();
    this.agree(() => {
      if (isErr(this.s.core.sync(text))) return false;
      this.s.refresh();
      return true;
    });
  }

  /** A change made here into the shared text, and this tab's picks. */
  private push(): void {
    const s = this.s;
    if (s.ui.sel !== this.seenSel) {
      this.seenSel = s.ui.sel;
      this.provider.awareness.setLocalStateField("sel", [...s.ui.sel.nodes, ...s.ui.sel.edges]);
    }
    if (this.busy || !this.joined || s.snap === this.seenSnap) return;
    this.seenSnap = s.snap;
    const next = s.core.export().text;
    if (next === this.synced) return;
    if (this.room.readOnly) {
      if (!this.warned) s.toast(t("dg.live.viewOnly"));
      this.warned = true;
      this.pull();
      return;
    }
    this.write(next, Origin.Local);
    this.synced = next;
  }

  private write(next: string, origin: Origin): void {
    const edits = lineEdits(this.text.toString(), next);
    if (edits.length === 0) return;
    this.doc.transact(() => {
      for (const [at, del, ins] of edits) {
        if (del > 0) this.text.delete(at, del);
        if (ins) this.text.insert(at, ins);
      }
    }, origin);
  }

  private tidyLater(ms: number): void {
    window.clearTimeout(this.settle);
    this.settle = window.setTimeout(() => this.tidy(), ms);
  }

  /** The core's text back into the shared one, by the lowest writer only. */
  private tidy(): void {
    if (this.room.readOnly || !this.joined) return;
    let lowest = this.doc.clientID;
    this.provider.awareness.getStates().forEach((st, client) => {
      if ((st as { write?: unknown }).write === true && client < lowest) lowest = client;
    });
    if (lowest !== this.doc.clientID) return;
    const mine = this.s.core.export().text;
    if (this.text.toString() !== mine) this.write(mine, Origin.Tidy);
    this.synced = mine;
  }

  /** Where this person's pointer is, for the others; null when it left. */
  point(p: { x: number; y: number } | null): void {
    const now = performance.now();
    if (p && now - this.pointerAt < 40) return;
    this.pointerAt = now;
    this.provider.awareness.setLocalStateField("pointer", p && { x: Math.round(p.x), y: Math.round(p.y) });
  }

  undoStep(): void {
    this.undo.undo();
  }

  redoStep(): void {
    this.undo.redo();
  }

  stop(): void {
    window.clearTimeout(this.settle);
    this.off();
    this.undo.destroy();
    this.provider.destroy();
    this.doc.destroy();
    this.s.live = null;
    this.s.emit("people");
    this.s.emit("model");
  }
}
