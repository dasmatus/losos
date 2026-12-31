/* The diagram as a file: a new one, opening one from this computer or
 * LosOS Cloud, downloading it, saving it back, a picture of it, and the copy
 * this browser keeps. Saving names the version it read (`ifMatch`), so two
 * tabs do not overwrite each other in silence. */

import { t } from "@/lib/i18n";
import { CloudFail, readFile, writeFile } from "../canvas/cloud";
import { exportPng, exportSvg } from "../canvas/export";
import { live, setLive } from "../live/session";
import { download, Limit, writeLast } from "../files";
import { type DiagramStore, nothingPicked } from "../store";
import { isErr } from "../core";
import { answer, problem } from "./answer";
import type { RoomOps } from "./room";

export class FileOps {
  constructor(
    private readonly s: DiagramStore,
    private readonly room: RoomOps,
  ) {}

  /** An empty canvas. What it replaced can be had back from the toast: this
   *  browser may have held the only copy. */
  startNew(): void {
    const s = this.s;
    const before = s.snap.nodes.length === 0 ? null : { text: s.core.export().text, file: s.cloudFile };
    setLive(null);
    s.core.startNew();
    s.cloudFile = null;
    s.unopened = null;
    s.ui = { ...s.ui, sel: nothingPicked(), editing: null, arm: null };
    s.refresh();
    s.fit();
    if (before !== null) s.toast(t("dg.toast.startedNew"), { label: t("dg.toast.bringBack"), onClick: () => this.bringBack(before.text, before.file) });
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
    const file = s.cloudFile;
    return () => {
      const now = s.core.export();
      if (now.text === text) return;
      s.toast(t("dg.toast.openedOver", { name: now.name }), { label: t("dg.toast.bringBack"), onClick: () => this.bringBack(text, file) });
    };
  }

  private bringBack(text: string, file: DiagramStore["cloudFile"]): void {
    setLive(null);
    if (!this.load(text, "")) return;
    this.s.cloudFile = file;
    this.s.emit("model");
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

  async openLocal(file: File): Promise<void> {
    if (file.size > Limit.FileBytes) {
      this.s.toast(t("dg.err.tooBig"));
      return;
    }
    setLive(null);
    if (this.load(await file.text(), file.name)) this.s.cloudFile = null;
  }

  async download(): Promise<void> {
    const doc = this.s.core.export();
    const r = await download(doc.filename, doc.text);
    if (r === "unsupported") this.s.toast(t("dg.toast.cannotSave"));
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
      s.cloudFile = { path, etag: f.etag, ...(f.id === undefined ? {} : { id: f.id }) };
      s.emit("model");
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
      const e = await writeFile(path, doc.text, guard);
      s.cloudFile = { path, etag: e.etag, id: e.id };
      s.emit("model");
      s.toast(t("dg.cloud.saved", { name: doc.name, path }));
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
      await this.download();
      return;
    }
    if ((await this.saveCloud(s.cloudFile.path)) === "changed") s.toast(t("dg.cloud.changedElsewhere"));
  }

  async picture(kind: "svg" | "png"): Promise<void> {
    const s = this.s;
    if (s.snap.nodes.length === 0) {
      s.toast(t("dg.toast.nothingToExport"));
      return;
    }
    const base = s.core.export().filename.replace(/\.canvas$/, "");
    const svg = exportSvg(s);
    const blob = kind === "svg" ? new Blob([svg], { type: "image/svg+xml" }) : await exportPng(svg);
    if (!blob) {
      s.toast(t("dg.toast.pngFailed"));
      return;
    }
    if ((await download(`${base}.${kind}`, blob)) === "unsupported") s.toast(t("dg.toast.cannotSave"));
  }

  /** Every 2 s and on pagehide: the diagram, when it changed, for next time. */
  keepLast(): void {
    const text = this.s.core.takeLast();
    if (text) writeLast(text);
  }
}
