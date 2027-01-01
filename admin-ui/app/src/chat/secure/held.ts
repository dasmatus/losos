/* What holds a room's Send button: the text in its message box, for as long
 * as that text is there, and received messages, until a person says they are
 * not confidential or the room moves to SDSMM. The draft's part lives in this
 * page alone; the messages' part in this browser, per person and room. */

import type { Category } from "../sensitive/detector";
import { isSuperDuperCategory, localStorageOrNull, RoomChange, type SuperDuperStorage } from "./storage";

/** Where the page keeps what it remembers of a room's messages. */
enum HeldKey {
  Messages = "losos.sdsmm.held.",
  Released = "losos.sdsmm.released.",
}

enum Most {
  /** Messages a room remembers as released. */
  Released = 50,
}

/** What the card shows: a ground, and the message it is from, if one. */
export interface Ground {
  category: Category;
  event: string | null;
}

interface HeldMessage {
  event: string;
  category: Category;
}

/** The message box of one room: what was found in it, and whether its
 *  writer said that the text is not confidential. */
interface Draft {
  category: Category | null;
  released: boolean;
}

export class Held {
  private static readonly drafts = new Map<string, Draft>();

  /** What holds `scope`'s Send button, the message box first; null is open. */
  static ground(scope: string, storage: SuperDuperStorage | null = localStorageOrNull()): Ground | null {
    const typed = Held.of(scope).category;
    if (typed !== null) return { category: typed, event: null };
    return Held.messages(scope, storage)[0] ?? null;
  }

  /** The check's answer for the text now in the message box. */
  static draft(scope: string, category: Category | null): void {
    const draft = Held.of(scope);
    const next = draft.released ? null : category;
    if (draft.category === next) return;
    draft.category = next;
    RoomChange.announce();
  }

  /** The message box is empty: nothing in it holds, and the next text is checked. */
  static emptied(scope: string): void {
    const held = Held.of(scope).category !== null;
    Held.drafts.delete(scope);
    if (held) RoomChange.announce();
  }

  /** The check's answer for a received message. */
  static message(scope: string, event: string, category: Category, storage: SuperDuperStorage | null = localStorageOrNull()): void {
    const messages = Held.messages(scope, storage);
    if (Held.knows(scope, event, storage)) return;
    Held.write(HeldKey.Messages + scope, [...messages, { event, category }], storage);
  }

  /** Whether a message was found or released before. */
  static knows(scope: string, event: string, storage: SuperDuperStorage | null = localStorageOrNull()): boolean {
    return Held.messages(scope, storage).some((one) => one.event === event) || Held.released(scope, storage).includes(event);
  }

  /** A person says that what the card shows is not confidential. */
  static release(scope: string, ground: Ground, storage: SuperDuperStorage | null = localStorageOrNull()): void {
    if (ground.event === null) {
      const draft = Held.of(scope);
      draft.released = true;
      draft.category = null;
      RoomChange.announce();
      return;
    }
    Held.write(HeldKey.Released + scope, [...Held.released(scope, storage), ground.event].slice(-Most.Released), storage);
    Held.drop(scope, ground.event, storage);
  }

  /** Forget one message, such as one its sender deleted. */
  static drop(scope: string, event: string, storage: SuperDuperStorage | null = localStorageOrNull()): void {
    Held.write(HeldKey.Messages + scope, Held.messages(scope, storage).filter((one) => one.event !== event), storage);
  }

  /** The room moved to SDSMM: nothing holds it any more. */
  static moved(scope: string, storage: SuperDuperStorage | null = localStorageOrNull()): void {
    Held.drafts.delete(scope);
    Held.write(HeldKey.Messages + scope, [], storage);
  }

  private static of(scope: string): Draft {
    const draft = Held.drafts.get(scope) ?? { category: null, released: false };
    Held.drafts.set(scope, draft);
    return draft;
  }

  private static messages(scope: string, storage: SuperDuperStorage | null): HeldMessage[] {
    return Held.read(HeldKey.Messages + scope, storage).filter((one): one is HeldMessage => {
      const held = one as Partial<HeldMessage> | null;
      return typeof held?.event === "string" && isSuperDuperCategory(held.category);
    });
  }

  private static released(scope: string, storage: SuperDuperStorage | null): string[] {
    return Held.read(HeldKey.Released + scope, storage).filter((one): one is string => typeof one === "string");
  }

  private static read(key: string, storage: SuperDuperStorage | null): unknown[] {
    try {
      const parsed: unknown = JSON.parse(storage?.getItem(key) ?? "[]");
      return Array.isArray(parsed) ? parsed : [];
    } catch {
      return [];
    }
  }

  private static write(key: string, list: readonly unknown[], storage: SuperDuperStorage | null): void {
    try {
      if (list.length === 0) storage?.removeItem(key);
      else storage?.setItem(key, JSON.stringify(list));
    } catch {
      // A full or blocked storage keeps nothing; the page goes on.
    }
    RoomChange.announce();
  }
}
