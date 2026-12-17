/* What the confidentiality card watches: the box's AI switch, a room's
 * incoming text, and one detector every room shares, so its model worker
 * loads once however many rooms are opened. */

import type { MatrixEvent, Room } from "matrix-js-sdk";
import { combinedDetector, type Detector } from "../sensitive/detector";

export async function modelAllowed(): Promise<boolean> {
  try {
    const response = await fetch("/api/ai", { cache: "no-store", credentials: "same-origin" });
    if (response.status === 404) return true;
    if (!response.ok) return true;
    const answer = (await response.json()) as { disable?: unknown; sensitive?: unknown };
    return answer.disable !== true && answer.sensitive !== false;
  } catch {
    return true;
  }
}

export function incomingTextEvents(room: Room, me: string): MatrixEvent[] {
  return room
    .getLiveTimeline()
    .getEvents()
    .filter((ev) => {
      if (ev.getType() !== "m.room.message") return false;
      if (ev.isRedacted()) return false;
      if (ev.getContent()["msgtype"] !== "m.text") return false;
      if (ev.getSender() === me) return false;
      return ev.getId() !== undefined;
    });
}

export class SharedDetector {
  private static detector: Detector | null = null;
  private static allowed = false;

  static allow(value: boolean): void {
    SharedDetector.allowed = value;
  }

  static get(): Detector {
    SharedDetector.detector ??= combinedDetector({ modelAllowed: () => SharedDetector.allowed });
    return SharedDetector.detector;
  }
}
