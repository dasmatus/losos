/* The diagram as a file: a new one, opening one from this computer or
 * LosOS Cloud, saving it back, and the copy this browser keeps. Saving names
 * the version it read (`ifMatch`), so two tabs do not overwrite each other
 * in silence. */

import { t } from "@/lib/i18n";
import { isPackedCanvas } from "@/lib/canvas-files";
import { CloudFail, readFile, writeFile } from "../canvas/cloud";
import { type Held, isPicture, namesInside, nothingHeld, pack, putInside, unpack } from "../canvas/pack";
import { live, setLive } from "../live/session";
import { Limit, writeLast } from "../files";
import { type DiagramStore, nothingPicked } from "../store";
import { answer } from "./answer";
import type { CardOps } from "./cards";
import type { DownloadOps } from "./downloads";
import type { RoomOps } from "./room";

export class FileOps {
  constructor(
    private readonly s: DiagramStore,
    private readonly room: RoomOps,
    private readonly cards: CardOps,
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
    s.ui = { ...s.ui, sel: nothingPicked(), editing: null, arm: null };
    s.refresh();
    s.fit();
    if (before !== null) s.toast(t("dg.toast.startedNew"), { label: t("dg.toast.bringBack"), onClick: () => this.bringBack(before.text, before.file, before.held) });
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
      setLive(null);
      if (this.load(read.text, file.name)) this.from(null, read.held);
    } catch (e) {
      this.s.toast(e instanceof CloudFail && e.code === "badBody" ? t("dg.err.notACanvas") : t("dg.err.packedAway"));
    }
  }

  /** Puts down a card for the file `path` in LosOS Cloud. While a packed
   *  diagram is edited live its text alone is written back, so a picture
   *  goes into the file here; any other save takes it along. */
  async place(path: string, x: number, y: number): Promise<void> {
    const s = this.s;
    const open = s.cloudFile;
    let file = path;
    if (live() && open?.id !== undefined && isPackedCanvas(open.path) && isPicture(path)) {
      try {
        file = await putInside(open.id, path);
      } catch {
        s.toast(t("dg.toast.pictureLinked"));
      }
      if (s.cloudFile?.id !== open.id) return;
    }
    this.cards.add({ kind: "file", file }, x, y);
  }

  rename(name: string): void {
    const s = this.s;
    answer(s, s.core.rename(name));
    s.refresh();
  }

  private problem(e: unknown): string {
    if (e instanceof CloudFail && ["signIn", "notFound", "full"].includes(e.code)) return t(`dg.cloud.${e.code as "signIn"}`);
    return t("dg.cloud.failed");
  }

  async openCloud(path: string): Promise<boolean> {
    const s = this.s;
    try {
      const f = await readFile(path);
      if (f.text.length > Limit.FileBytes) {
        s.toast(t("dg.err.tooBig"));
        return false;
      }
      setLive(null);
      if (!this.load(f.text, path.slice(path.lastIndexOf("/") + 1))) return false;
      this.from({ path, etag: f.etag, ...(f.id === undefined ? {} : { id: f.id }) }, nothingHeld());
      if (f.id !== undefined) void this.room.join(f.id);
      return true;
    } catch (e) {
      s.toast(this.problem(e));
      return false;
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
      s.toast(this.problem(e));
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
