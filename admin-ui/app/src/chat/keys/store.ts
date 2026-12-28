/* The person's seals on the box (GET, PUT and DELETE /api/chat/keys,
 * backend/plugins/chatkeys). Only that person reads or writes them, and
 * the box keeps nothing it could open. */

import { chatKeys, chatKeysSave } from "@/graph/box/chat-keys";
import { orRefused } from "../session";
import type { Seal } from "./seal";

export class KeyStore {
  /** Every seal the person keeps, one per passkey. */
  static async list(): Promise<Seal[]> {
    const answer = await orRefused(chatKeys<{ seals?: Seal[] }>({ anonymous: true }));
    return answer.seals ?? [];
  }

  /** The seals of passkeys made on this page's host. */
  static async here(rpId: string): Promise<Seal[]> {
    return (await KeyStore.list()).filter((seal) => seal.rpId === rpId);
  }

  /** Keep `seal` in place of its passkey's; `fresh` drops the others too. */
  static async save(seal: Seal, fresh: boolean): Promise<void> {
    await orRefused(chatKeysSave({ input: { seal, fresh } }, { anonymous: true }));
  }
}
