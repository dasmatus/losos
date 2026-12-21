/* The person's seals on the box (GET, PUT and DELETE /api/chat/keys,
 * backend/plugins/chatkeys). Only that person reads or writes them, and
 * the box keeps nothing it could open. */

import { getJson } from "../session";
import type { Seal } from "./seal";

export class KeyStore {
  /** Every seal the person keeps, one per passkey. */
  static async list(): Promise<Seal[]> {
    const answer = await getJson<{ seals?: Seal[] }>("/api/chat/keys");
    return answer.seals ?? [];
  }

  /** The seals of passkeys made on this page's host. */
  static async here(rpId: string): Promise<Seal[]> {
    return (await KeyStore.list()).filter((seal) => seal.rpId === rpId);
  }

  /** Keep `seal` in place of its passkey's; `fresh` drops the others too. */
  static async save(seal: Seal, fresh: boolean): Promise<void> {
    await getJson("/api/chat/keys", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ seal, fresh }),
    });
  }
}
