/* The diagram as a file: a new one, opening one from this computer or
 * LosOS Cloud, saving it back, and the copy this browser keeps. Saving names
 * the version it read (`ifMatch`), so two tabs do not overwrite each other
 * in silence. */

import { t } from "@/lib/i18n";
import { isPackedCanvas } from "@/lib/canvas-files";
import { CloudFail, readFile, writeFile } from "../canvas/cloud";
import { type Held, namesInside, nothingHeld, pack, unpack } from "../canvas/pack";
import { live, setLive } from "../live/session";
import { Limit, writeLast } from "../files";
import { type DiagramStore, nothingPicked } from "../store";
import { isErr } from "../core";
import { answer, problem } from "./answer";
import type { DownloadOps } from "./downloads";
import type { RoomOps } from "./room";

export class FileOps {
  constructor(
    private readonly s: DiagramStore,
    private readonly room: RoomOps,
    private readonly downloads: DownloadOps,
  ) {}

  /** An empty canvas. What it replaced can be had back from the toast: this
   *  browser may have held the only copy. */
  startNew(): void {
    const s = this.s;
    const before = s.snap.nodes.length === 0 ? null : { text: s.core.export().text, file: s.cloudFile, held: s.held };
    setLive(null);
    s.core.startNew();
    s.cloudFile = null;
    s.held = nothingHeld();
    s.unopened = null;
    s.ui = { ...s.ui, sel: nothingPicked(), editing: null, arm: null };
    s.refresh();
    s.fit();
    if (before !== null) s.toast(t("dg.toast.startedNew"), { label: t("dg.toast.bringBack"), onClick: () => this.bringBack(before.text, before.file, before.held) });
  }

  /** Why `text` is no diagram, or null. The open one stays as it is. */
  refused(text: string): string | null {
    const r = this.s.core.peek(text);
    if (!isErr(r)) return null;
    return r.error === "notACanvas" ? t("dg.unopened.broken") : problem(r);
  }

  /** The open diagram, when this browser may hold the only copy of it: call
   *  before another file takes its place, and the answer after. */
  replacing(): () => void {
    const s = this.s;
    if (s.snap.nodes.length === 0 || s.live?.state === "live") return () => {};
    const text = s.core.export().text;
    const { cloudFile: file, held } = s;
    return () => {
      const now = s.core.export();
      if (now.text === text) return;
      s.toast(t("dg.toast.openedOver", { name: now.name }), { label: t("dg.toast.bringBack"), onClick: () => this.bringBack(text, file, held) });
    };
  }

  private bringBack(text: string, file: DiagramStore["cloudFile"], held: Held): void {
    setLive(null);
    if (!this.load(text, "")) return;
    this.from(file, held);
    if (file?.id !== undefined) void this.room.join(file.id);
  }

  /** Reads `text` into the canvas; false (with a toast) when it is not a diagram. */
  load(text: string, fileName: string): boolean {
    const s = this.s;
    const r = answer(s, s.core.open(text, fileName));
    if (!r) return false;
    s.unopened = null;
    s.ui = { ...s.ui, sel: nothingPicked(), editing: null, arm: null };
    s.refresh();
    s.fit();
    if (r.skipped) s.toast(t("dg.toast.openedSkipped", { name: r.name, count: r.skipped }));
    return true;
  }

  /** Where the diagram on the canvas and its pictures came from. */
  private from(file: DiagramStore["cloudFile"], held: Held): void {
    this.s.cloudFile = file;
    this.s.held = held;
    this.s.refresh();
  }

  async openLocal(file: File): Promise<void> {
    const packed = isPackedCanvas(file.name);
    if (file.size > (packed ? Limit.PackedBytes : Limit.FileBytes)) {
      this.s.toast(t("dg.err.tooBig"));
      return;
    }
    try {
      const read = packed ? await unpack(file) : { text: await file.text(), held: nothingHeld() };
      const why = this.refused(read.text);
      if (why !== null) {
        this.s.toast(why);
        return;
      }
      const replaced = this.replacing();
      setLive(null);
      if (!this.load(read.text, file.name)) return;
      this.from(null, read.held);
      replaced();
    } catch (e) {
      this.s.toast(e instanceof CloudFail && e.code === "badBody" ? t("dg.err.notACanvas") : t("dg.err.packedAway"));
    }
  }

  rename(name: string): void {
    const s = this.s;
    answer(s, s.core.rename(name));
    s.refresh();
  }

  private failure(e: unknown): string {
    if (e instanceof CloudFail && ["signIn", "notFound", "full"].includes(e.code)) return t(`dg.cloud.${e.code as "signIn"}`);
    return t("dg.cloud.failed");
  }

  /** Opens a file of LosOS Cloud; false, with a toast, when it cannot. */
  async openCloud(path: string): Promise<boolean> {
    const why = await this.fromCloud(path);
    if (why !== null) this.s.toast(why);
    return why === null;
  }

  /** Opens a file of LosOS Cloud, or answers why not. The diagram that is
   *  open, and its room, are left only once the new one can be read. */
  async fromCloud(path: string): Promise<string | null> {
    const s = this.s;
    try {
      const f = await readFile(path);
      const why = this.refused(f.text);
      if (why !== null) return why;
      const replaced = this.replacing();
      setLive(null);
      if (!this.load(f.text, path.slice(path.lastIndexOf("/") + 1))) return t("dg.unopened.broken");
      this.from({ path, etag: f.etag, ...(f.id === undefined ? {} : { id: f.id }) }, nothingHeld());
      if (f.id !== undefined) void this.room.join(f.id);
      replaced();
      return null;
    } catch (e) {
      return this.failure(e);
    }
  }

  /** Saves at `path`. `etag`: overwrite that version; by default the one
   *  this tab read, or a new file. "changed": someone saved it meanwhile. */
  async saveCloud(path: string, etag?: string): Promise<"saved" | "changed" | "failed"> {
    const s = this.s;
    const doc = s.core.export();
    const guard = etag ?? (s.cloudFile?.path === path ? s.cloudFile.etag || "*" : null);
    try {
      const packed = isPackedCanvas(path);
      const pictures = { held: s.held, from: s.cloudFile?.path };
      const name = path.slice(path.lastIndexOf("/") + 1);
      const body = packed && s.held.size > 0 ? await pack(name, doc.text, pictures) : doc.text;
      const e = await writeFile(path, body, guard, pictures.from);
      this.from({ path, etag: e.etag, id: e.id }, packed ? nothingHeld() : s.held);
      s.toast(!packed && namesInside(doc.text) ? t("dg.toast.picturesLeft") : t("dg.cloud.saved", { name: doc.name, path }));
      if (live()?.file !== e.id) void this.room.join(e.id);
      return "saved";
    } catch (e) {
      if (e instanceof CloudFail && (e.status === 412 || e.code === "exists")) return "changed";
      s.toast(this.failure(e));
      return "failed";
    }
  }

  /** Ctrl+S: the room keeps the file as it goes; else back to LosOS Cloud,
   *  else a download. */
  async saveQuick(): Promise<void> {
    const s = this.s;
    if (live() && s.live?.state !== "offline") {
      s.toast(s.live?.readOnly ? t("dg.live.viewOnly") : t("dg.live.saved"));
      return;
    }
    if (!s.cloudFile) {
      await this.downloads.packed();
      return;
    }
    if ((await this.saveCloud(s.cloudFile.path)) === "changed") s.toast(t("dg.cloud.changedElsewhere"));
  }

  /** Every 2 s and on pagehide: the diagram, when it changed, for next time. */
  keepLast(): void {
    const text = this.s.core.takeLast();
    if (text) writeLast(text);
  }
}
