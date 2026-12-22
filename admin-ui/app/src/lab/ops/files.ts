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
import { answer } from "./answer";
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
    s.ui = { ...s.ui, sel: nothingPicked(), editing: null, arm: null };
    s.refresh();
    s.fit();
    if (before !== null) s.toast(t("dg.toast.startedNew"), { label: t("dg.toast.bringBack"), onClick: () => this.bringBack(before.text, before.file) });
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
      s.cloudFile = { path, etag: f.etag, ...(f.id === undefined ? {} : { id: f.id }) };
      s.emit("model");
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
      const e = await writeFile(path, doc.text, guard);
      s.cloudFile = { path, etag: e.etag, id: e.id };
      s.emit("model");
      s.toast(t("dg.cloud.saved", { name: doc.name, path }));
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
