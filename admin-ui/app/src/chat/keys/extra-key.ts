/* A second key to the secret storage. Every secret there may be encrypted
 * under several keys, so a device that can read the messages adds a key for
 * a new passkey and leaves the keys other passkeys open as they are. */

import type { MatrixClient } from "matrix-js-sdk";
import { ServerSideSecretStorageImpl } from "matrix-js-sdk/lib/secret-storage";
import type { SecretKeys } from "../session";

type Bytes = Uint8Array<ArrayBuffer>;
type Encrypted = { encrypted?: Record<string, unknown> } | null;

enum Name {
  Algorithm = "m.secret_storage.v1.aes-hmac-sha2",
  Master = "m.cross_signing.master",
  SelfSigning = "m.cross_signing.self_signing",
  UserSigning = "m.cross_signing.user_signing",
  Backup = "m.megolm_backup.v1",
}

export class ExtraKey {
  private readonly client: MatrixClient;
  private readonly keys: SecretKeys;

  constructor(client: MatrixClient, keys: SecretKeys) {
    this.client = client;
    this.keys = keys;
  }

  /** Every key the secrets are encrypted under, the default one first. */
  static async ids(client: MatrixClient): Promise<string[]> {
    const usual = await client.secretStorage.getDefaultKeyId();
    const stored = Object.keys((await client.secretStorage.isStored(Name.Master)) ?? {});
    return [...new Set(usual === null ? stored : [usual, ...stored])];
  }

  /** Which storage key `key` is: the default one, or one added later. */
  static async idOf(client: MatrixClient, key: Bytes): Promise<string | null> {
    const storage = client.secretStorage;
    const usual = await storage.getKey();
    if (usual === null) throw new Error("no secret storage key");
    type Info = Parameters<typeof storage.checkKey>[1];
    if (await storage.checkKey(key, usual[1] as Info)) return usual[0];
    const others = Object.entries((await storage.isStored(Name.Master)) ?? {});
    for (const [id, info] of others) if (await storage.checkKey(key, info)) return id;
    return null;
  }

  /** Makes the key and encrypts this device's secrets under it too. */
  async add(): Promise<Bytes> {
    const crypto = this.client.getCrypto();
    if (crypto?.exportSecretsBundle === undefined) throw new Error("chat has no encryption on this page");
    const secrets = await crypto.exportSecretsBundle();
    const { privateKey } = await crypto.createRecoveryKeyFromPassphrase();
    const storage = this.beside();
    const { keyId } = await storage.addKey(Name.Algorithm, { key: privateKey });
    this.keys.set(keyId, privateKey);
    await storage.store(Name.Master, secrets.cross_signing.master_key, [keyId]);
    await storage.store(Name.SelfSigning, secrets.cross_signing.self_signing_key, [keyId]);
    await storage.store(Name.UserSigning, secrets.cross_signing.user_signing_key, [keyId]);
    if (secrets.backup !== undefined) await storage.store(Name.Backup, secrets.backup.key, [keyId]);
    if ((await storage.getDefaultKeyId()) === null) await storage.setDefaultKeyId(keyId);
    return privateKey;
  }

  /** The storage, whose writes keep what is encrypted under other keys. */
  private beside(): ServerSideSecretStorageImpl {
    const client = this.client;
    const adapter = Object.create(client) as MatrixClient;
    adapter.setAccountData = async (type, content) => {
      const next = content as Encrypted;
      if (next?.encrypted === undefined) return client.setAccountData(type, content);
      const old = (await client.getAccountDataFromServer(type)) as Encrypted;
      return client.setAccountData(type, { ...next, encrypted: { ...old?.encrypted, ...next.encrypted } } as typeof content);
    };
    return new ServerSideSecretStorageImpl(adapter, {
      getSecretStorageKey: ({ keys }) => this.keys.get(Object.keys(keys)),
    });
  }
}
