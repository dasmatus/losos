/* The chat keys' browser half on a bare page, for tests/chat-keys.browser.ts:
 * the passkey, the seal and the whole flow over a stand-in Matrix client
 * whose secret storage is the SDK's own, over account data kept here. */

import { ServerSideSecretStorageImpl } from "matrix-js-sdk/lib/secret-storage";
import { ChatKeys } from "../../../src/chat/keys/flow";
import { type AskPasskey, ChatPasskey } from "../../../src/chat/keys/passkey";
import { SecretKeys } from "../../../src/chat/session";

enum Secret {
  Master = "m.cross_signing.master",
  SelfSigning = "m.cross_signing.self_signing",
  UserSigning = "m.cross_signing.user_signing",
  Backup = "m.megolm_backup.v1",
}

/** What the homeserver keeps, shared by the devices of one person. */
class Account {
  #data = new Map<string, unknown>();
  get data() { return this.#data; }
}

/** A Matrix client with only what flow.ts asks of it, and a log of the
 *  crypto calls. Its secrets are the words the test reads back. */
class StandIn {
  #calls: string[] = [];
  get calls() { return this.#calls; }
  #account: Account;
  #keys = new SecretKeys();
  get keys() { return this.#keys; }
  #storage: ServerSideSecretStorageImpl;
  get secretStorage() { return this.#storage; }

  constructor(account: Account) {
    this.#account = account;
    this.#storage = new ServerSideSecretStorageImpl(this as never, { getSecretStorageKey: ({ keys }) => this.#keys.get(Object.keys(keys)) });
  }

  getSafeUserId = () => "@eva:localhost";
  getAccountDataFromServer = async (type: string) => this.#account.data.get(type) ?? null;
  setAccountData = async (type: string, content: unknown) => {
    this.#account.data.set(type, content);
    return {};
  };
  /** The SDK waits for the default key to come back on a sync. */
  on = (_event: string, heard: (event: unknown) => void) => {
    const type = "m.secret_storage.default_key";
    setTimeout(() => heard({ getType: () => type, getContent: () => this.#account.data.get(type) }), 50);
  };
  removeListener = () => undefined;
  off = () => undefined;

  getCrypto = () => ({
    createRecoveryKeyFromPassphrase: async () => ({ privateKey: crypto.getRandomValues(new Uint8Array(32)), keyInfo: {} }),
    bootstrapCrossSigning: async () => void this.#calls.push("crossSigning"),
    bootstrapSecretStorage: async (opts: { createSecretStorageKey: () => Promise<{ privateKey: Uint8Array<ArrayBuffer> }> }) => {
      const key = (await opts.createSecretStorageKey()).privateKey;
      const { keyId } = await this.#storage.addKey("m.secret_storage.v1.aes-hmac-sha2", { key });
      this.#keys.set(keyId, key);
      await this.#storage.setDefaultKeyId(keyId);
      for (const name of Object.values(Secret)) await this.#storage.store(name, `the ${name}`);
      this.#keys = new SecretKeys();
      this.#calls.push("secretStorage");
    },
    exportSecretsBundle: async () => ({
      cross_signing: { master_key: `the ${Secret.Master}`, self_signing_key: `the ${Secret.SelfSigning}`, user_signing_key: `the ${Secret.UserSigning}` },
      backup: { key: `the ${Secret.Backup}` },
    }),
    loadSessionBackupPrivateKeyFromSecretStorage: async () => void this.#calls.push("backupKey"),
    checkKeyBackupAndEnable: async () => ({}),
    restoreKeyBackup: async () => void this.#calls.push("restore"),
  });

  /** Every secret, read with the keys this page holds. */
  secrets = () => Promise.all(Object.values(Secret).map((name) => this.#storage.get(name).catch(() => null)));
}

const flow = (client: StandIn) => new ChatKeys(client as never, client.keys);

const use: AskPasskey = async (salt) => ChatPasskey.use(await ChatPasskey.mine(), salt);

Object.assign(window, { ChatPasskey, Account, StandIn, flow, use, account: new Account() });
