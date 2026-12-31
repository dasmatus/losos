/* Editing together: a diagram in LosOS Cloud opens in its file's room, and
 * a diagram shared from another box opens in that box's room. Who the
 * person is (name, colour, picture) comes from their profile. */

import type { PresenceUser } from "@/cloud/collab/cursors";
import { ACCENTS, type Accent, accentFor, nameOf } from "@/cloud/collab/people";
import { t } from "@/lib/i18n";
import { roomInfo } from "../canvas/cloud";
import { nothingHeld } from "../canvas/pack";
import { live, type Room, setLive } from "../live/session";
import { LiveDiagram } from "../live/shared";
import type { DiagramStore } from "../store";

export class RoomOps {
  /** Set by FileOps: reads a room's text in as a fresh diagram. */
  #load: (text: string, name: string) => boolean = () => false;
  get load() { return this.#load; }
  set load(value: (text: string, name: string) => boolean) { this.#load = value; }

  constructor(private readonly s: DiagramStore) {}

  /** Opens file `id`'s room, where this box has one. */
  async join(id: number): Promise<void> {
    const s = this.s;
    setLive(null);
    const info = await roomInfo(id);
    if (!info || info.perm === "none" || s.cloudFile?.id !== id) return;
    const me = await this.presence(info.me);
    if (s.cloudFile?.id !== id || live()) return;
    this.start({ file: id, readOnly: info.perm === "read", from: null }, me);
  }

  /** A diagram someone on another box shared with the person here. */
  async openShared(share: string, id: number): Promise<boolean> {
    const s = this.s;
    const info = await roomInfo(id, share);
    if (!info || info.perm === "none") {
      s.toast(t("dg.cloud.notFound"));
      return false;
    }
    const me = await this.presence(info.me);
    setLive(null);
    this.start(
      {
        file: id,
        share,
        readOnly: info.perm === "read",
        from: { name: info.name, owner: info.owner, box: info.box },
        opening: (text) => {
          if (!this.#load(text, info.name)) return false;
          s.cloudFile = null;
          s.held = nothingHeld();
          return true;
        },
      },
      me,
    );
    return true;
  }

  leave(): void {
    setLive(null);
  }

  private start(room: Room, me: PresenceUser): void {
    setLive(new LiveDiagram(this.s, room, me));
    this.s.emit("model");
  }

  /** Their profile's colour and picture; their name's colour until then. */
  private async presence(me: { name: string; address: string }): Promise<PresenceUser> {
    const login = nameOf(me.address);
    let accent: Accent = accentFor(login);
    let picture: string | null = null;
    try {
      const r = await fetch(`/api/profiles/${encodeURIComponent(login)}`, { credentials: "same-origin", cache: "no-store" });
      if (r.ok) {
        const p = (await r.json()) as { accent?: Accent; picture?: string | null };
        if (p.accent && (ACCENTS as readonly string[]).includes(p.accent)) accent = p.accent;
        picture = typeof p.picture === "string" ? p.picture : null;
      }
    } catch {
      /* the colour of their name */
    }
    return { name: me.name, address: me.address, accent, picture };
  }
}
