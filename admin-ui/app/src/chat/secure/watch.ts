/* What the confidentiality card watches: the box's AI switch, a room's
 * incoming text, and one detector every room shares, so its model worker
 * loads once however many rooms are opened. */

import * as React from "react";
import type { MatrixEvent, Room } from "matrix-js-sdk";
import { aiFeatures } from "@/graph/box/assistant";
import { plainBody } from "../model";
import { combinedDetector, type Category, type Detector } from "../sensitive/detector";
import { Held } from "./held";

export async function modelAllowed(): Promise<boolean> {
  try {
    const answer = await aiFeatures<{ disable?: unknown; sensitive?: unknown }>({ anonymous: true });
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

/** What the card reads in one room. */
export interface Watched {
  room: Room;
  me: string;
  scope: string;
  /** The text in the message box. */
  draft: string;
  /** False while the mode is off or the conversation has moved. */
  on: boolean;
  /** Changes with every event of the room. */
  tick: number;
}

enum Wait {
  /** How long the keys rest before a draft is read, in milliseconds. */
  Draft = 800,
}

async function found(text: string): Promise<Category | null> {
  return await SharedDetector.get().detect(text).catch(() => null);
}

/** Whether the box lets the model help has been asked. */
function useModelAsked(): boolean {
  const [asked, setAsked] = React.useState(false);
  React.useEffect(() => {
    let live = true;
    void modelAllowed().then((allowed) => {
      if (!live) return;
      SharedDetector.allow(allowed);
      setAsked(true);
    });
    return () => {
      live = false;
    };
  }, []);
  return asked;
}

/** Checks the message box and the last received messages, and holds the
 *  room's Send button for what it finds (held.ts). */
export function useConfidentialityWatch({ room, me, scope, draft, on, tick }: Watched): void {
  const asked = useModelAsked();
  const seen = React.useRef<Set<string>>(new Set());

  React.useEffect(() => {
    seen.current = new Set();
    return () => Held.emptied(scope);
  }, [scope]);

  React.useEffect(() => {
    if (!on || draft.trim() === "") {
      Held.emptied(scope);
      return;
    }
    let current = true;
    const handle = window.setTimeout(() => {
      // An answer for a text that has changed since says nothing.
      void found(draft).then((category) => current && Held.draft(scope, category));
    }, Wait.Draft);
    return () => {
      current = false;
      window.clearTimeout(handle);
    };
  }, [draft, on, scope]);

  React.useEffect(() => {
    if (!on || !asked) return;
    const ground = Held.ground(scope);
    if (ground !== null && ground.event !== null && room.findEventById(ground.event)?.isRedacted() === true) Held.drop(scope, ground.event);
    for (const event of incomingTextEvents(room, me).slice(-5)) {
      const id = event.getId();
      if (id === undefined || seen.current.has(id)) continue;
      seen.current.add(id);
      if (Held.knows(scope, id)) continue;
      void found(plainBody(event.getContent())).then((category) => {
        if (category !== null) Held.message(scope, id, category);
      });
    }
  }, [asked, me, on, room, scope, tick]);
}
