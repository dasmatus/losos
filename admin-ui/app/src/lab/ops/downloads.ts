/* The diagram as a download: packed with its pictures, as the plain JSON
 * Canvas, or a picture of it. */

import { bareCanvas } from "@/lib/canvas-files";
import { t } from "@/lib/i18n";
import { exportPng, exportSvg } from "../canvas/export";
import { namesInside, pack } from "../canvas/pack";
import { download } from "../files";
import type { DiagramStore } from "../store";

export class DownloadOps {
  constructor(private readonly s: DiagramStore) {}

  /** One `.canvasx` with the pictures inside. The box packs it, so without
   *  LosOS Cloud on this page it is the plain file. */
  async packed(): Promise<void> {
    const s = this.s;
    if (!s.cloud) return this.plain();
    const doc = s.core.export();
    try {
      await this.offer(doc.filename, await pack(doc.filename, doc.text, { held: s.held, from: s.cloudFile?.path }));
    } catch {
      s.toast(t("dg.err.packedAway"));
    }
  }

  /** The `.canvas` that Obsidian opens, which links to its pictures. */
  async plain(): Promise<void> {
    const doc = this.s.core.export();
    await this.offer(`${bareCanvas(doc.filename)}.canvas`, doc.text);
    if (namesInside(doc.text)) this.s.toast(t("dg.toast.picturesLeft"));
  }

  private async offer(name: string, data: string | Blob): Promise<void> {
    if ((await download(name, data)) === "unsupported") this.s.toast(t("dg.toast.cannotSave"));
  }

  async picture(kind: "svg" | "png"): Promise<void> {
    const s = this.s;
    if (s.snap.nodes.length === 0) {
      s.toast(t("dg.toast.nothingToExport"));
      return;
    }
    const base = bareCanvas(s.core.export().filename);
    const svg = exportSvg(s);
    const blob = kind === "svg" ? new Blob([svg], { type: "image/svg+xml" }) : await exportPng(svg);
    if (!blob) {
      s.toast(t("dg.toast.pngFailed"));
      return;
    }
    await this.offer(`${base}.${kind}`, blob);
  }
}
