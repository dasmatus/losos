/* The file an address of Diagrams names: `?file=` is one in LosOS Cloud,
 * `?share=&fileId=` one shared from another box. The core outlives the
 * screen, so every visit asks again, once per entry of the browser's
 * history. A file that does not open is named in place of the canvas. */

import { t } from "@/lib/i18n";
import { probeCloud } from "../canvas/cloud";
import type { DiagramStore } from "../store";
import type { FileOps } from "./files";
import type { RoomOps } from "./room";

/** Puts the open file's path in the address bar, or none. */
export function showAddress(path: string | undefined): void {
  const search = path === undefined ? "" : `?file=${encodeURIComponent(path)}`;
  const { pathname } = window.location;
  if (!pathname.startsWith("/diagrams") || window.location.search === search) return;
  window.history.replaceState(window.history.state, "", pathname + search);
}

export class AddressOps {
  #visit: { key: string; opened: Promise<void> } | null = null;
  #again: () => Promise<void> = () => Promise.resolve();

  constructor(
    private readonly s: DiagramStore,
    private readonly files: FileOps,
    private readonly room: RoomOps,
  ) {}

  /** Opens what `search` names. The same visit asked twice opens it once. */
  follow(key: string, search: string): Promise<void> {
    if (this.#visit?.key !== key) {
      const before = this.#visit?.opened ?? Promise.resolve();
      this.#visit = { key, opened: before.then(() => this.open(search)) };
    }
    return this.#visit.opened;
  }

  /** Try the file that did not open once more. */
  again(): Promise<void> {
    return this.#again();
  }

  /** Leave it, for the diagram that was open before. */
  close(): void {
    this.s.unopened = null;
    this.s.refresh();
  }

  private async open(search: string): Promise<void> {
    const s = this.s;
    const q = new URLSearchParams(search);
    const share = q.get("share");
    const id = Number(q.get("fileId"));
    const file = q.get("file");
    const shared = share !== null && Number.isSafeInteger(id);
    s.unopened = null;
    if (!shared && file === null) return;
    // The file is open and its room carries every change to it.
    if (!shared && s.cloudFile?.path === file && s.live?.state === "live") return;
    this.#again = () => this.open(search);
    s.cloud ||= await probeCloud();
    const why = !s.cloud ? t("dg.cloud.failed") : shared ? await this.room.openShared(share, id) : await this.files.fromCloud(file ?? "");
    if (why === null) return;
    s.unopened = { name: shared ? t("dg.unopened.shared") : (file ?? "").replace(/^.*\//, ""), why };
    s.emit("model");
  }
}
