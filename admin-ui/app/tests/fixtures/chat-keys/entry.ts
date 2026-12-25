/* The chat keys' browser half on a bare page, for tests/chat-keys.browser.ts:
 * the passkey, the seal and the whole flow over a stand-in Matrix client. */

import { ChatKeys } from "../../../src/chat/keys/flow";
import { ChatPasskey, PasskeyError } from "../../../src/chat/keys/passkey";
import { Base64Url, KeySeal } from "../../../src/chat/keys/seal";
import { SecretKeys } from "../../../src/chat/session";

/** A Matrix client with only what flow.ts asks of it: the secret storage
 *  key it was set up with, and a log of the crypto calls. */
class StandIn {
  #calls: string[] = [];
  get calls() { return this.#calls; }
  #key: Uint8Array | null = null;
  get key() { return this.#key; }
  set key(value: Uint8Array | null) { this.#key = value; }
  #getSafeUserId = () => "@eva:localhost";
  get getSafeUserId() { return this.#getSafeUserId; }
  #secretStorage = {
    getKey: async () => (this.#key === null ? null : (["k1", {}] as const)),
    checkKey: async (key: Uint8Array) => this.#key !== null && key.length === this.#key.length && key.every((b, i) => b === this.#key?.[i]),
    getDefaultKeyId: async () => (this.#key === null ? null : "k1"),
  };
  get secretStorage() { return this.#secretStorage; }
  #getCrypto = () => ({
    createRecoveryKeyFromPassphrase: async () => ({ privateKey: crypto.getRandomValues(new Uint8Array(32)), keyInfo: {} }),
    bootstrapCrossSigning: async () => void this.#calls.push("crossSigning"),
    bootstrapSecretStorage: async (opts: { createSecretStorageKey: () => Promise<{ privateKey: Uint8Array }> }) => {
      this.#key = (await opts.createSecretStorageKey()).privateKey;
      this.#calls.push("secretStorage");
    },
    loadSessionBackupPrivateKeyFromSecretStorage: async () => void this.#calls.push("backupKey"),
    checkKeyBackupAndEnable: async () => ({}),
    restoreKeyBackup: async () => void this.#calls.push("restore"),
  });
  get getCrypto() { return this.#getCrypto; }
}

const person = { name: "eva", displayName: "Eva" };
const flow = (client: StandIn) => new ChatKeys(client as never, new SecretKeys(), person);

Object.assign(window, { ChatPasskey, PasskeyError, KeySeal, Base64Url, StandIn, flow });
