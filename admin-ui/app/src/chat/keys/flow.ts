/* What chat does with the keys on its own, so nobody copies a recovery
 * key: on the first device it makes one, seals it with a new chat passkey
 * (passkey.ts, seal.ts) and keeps the seal on the box before it sets up
 * cross-signing, secret storage and the key backup with it; on another
 * device one passkey prompt opens the seal and unlocks everything. */

import type { MatrixClient } from "matrix-js-sdk";
import type { SecretKeys } from "../session";
import { ChatPasskey, type PasskeyPerson } from "./passkey";
import { Base64Url, KeySeal, SealError } from "./seal";
import { KeyStore } from "./store";

type Bytes = Uint8Array<ArrayBuffer>;

export class ChatKeys {
  private readonly client: MatrixClient;
  private readonly keys: SecretKeys;
  private readonly person: PasskeyPerson;
  /** The first set-up while it runs, so an unlock asked for meanwhile waits. */
  private settingUp: Promise<void> | null = null;

  constructor(client: MatrixClient, keys: SecretKeys, person: PasskeyPerson) {
    this.client = client;
    this.keys = keys;
    this.person = person;
  }

  private crypto() {
    const crypto = this.client.getCrypto();
    if (crypto === undefined) throw new Error("chat has no encryption on this page");
    return crypto;
  }

  /** First device: a recovery key, sealed and kept before it is used. */
  async setUp(): Promise<void> {
    this.settingUp = this.makeKeys();
    try {
      await this.settingUp;
    } finally {
      this.settingUp = null;
    }
  }

  private async makeKeys(): Promise<void> {
    const crypto = this.crypto();
    const made = await crypto.createRecoveryKeyFromPassphrase();
    await this.seal(made.privateKey, true);
    // A first upload needs no password on this homeserver (MSC3967).
    await crypto.bootstrapCrossSigning({
      authUploadDeviceSigningKeys: async (makeRequest) => {
        await makeRequest(null);
      },
    });
    await crypto.bootstrapSecretStorage({ createSecretStorageKey: async () => made, setupNewKeyBackup: true });
    const keyId = await this.client.secretStorage.getDefaultKeyId();
    if (keyId !== null) this.keys.set(keyId, made.privateKey);
  }

  /** Seal `key` with a new chat passkey for this host and keep it. */
  async seal(key: Bytes, fresh: boolean): Promise<void> {
    const salt = KeySeal.salt();
    const made = await ChatPasskey.create(this.person, salt);
    const prf = made.prf ?? (await ChatPasskey.evaluate([{ credentialId: made.credentialId, salt }])).prf;
    const seal = await KeySeal.wrap(key, prf, salt, this.client.getSafeUserId(), ChatPasskey.rpId(), made.credentialId);
    await KeyStore.save(seal, fresh);
  }

  /** Another device: false when this host has no seal yet. */
  async unlock(): Promise<boolean> {
    // This page is still making the keys: the set-up unlocks it, no prompt.
    if (this.settingUp !== null) return this.settingUp.then(async () => (await this.held()) !== null, () => false);
    const seals = await KeyStore.here(ChatPasskey.rpId());
    const choices = seals.flatMap((seal) => {
      const salt = Base64Url.decode(seal.salt);
      return salt === null ? [] : [{ credentialId: seal.credentialId, salt }];
    });
    if (choices.length === 0) return false;
    const answer = await ChatPasskey.evaluate(choices);
    const seal = seals.find((s) => s.credentialId === answer.credentialId);
    if (seal === undefined) throw new SealError("a passkey with no seal answered");
    const key = await KeySeal.unwrap(seal, answer.prf, this.client.getSafeUserId());
    if (!(await this.open(key))) throw new SealError("the sealed key is not this account's");
    return true;
  }

  /** Unlock this device with the secret storage key: its cross-signing
   *  keys and the backup of older messages. False for a wrong key. */
  async open(key: Bytes): Promise<boolean> {
    const crypto = this.crypto();
    const found = await this.client.secretStorage.getKey();
    if (found === null) throw new Error("no secret storage key");
    const [keyId, info] = found;
    if (!(await this.client.secretStorage.checkKey(key, info as Parameters<typeof this.client.secretStorage.checkKey>[1]))) return false;
    this.keys.set(keyId, key);
    // Takes the cross-signing keys out of secret storage and signs this device.
    await crypto.bootstrapCrossSigning({});
    await crypto.loadSessionBackupPrivateKeyFromSecretStorage().catch(() => undefined);
    if ((await crypto.checkKeyBackupAndEnable()) !== null) await crypto.restoreKeyBackup().catch(() => undefined);
    return true;
  }

  /** The secret storage key, while this page load holds it. A set-up still
   *  running stores it last, after the device already reads as ready. */
  async held(): Promise<Bytes | null> {
    await this.settingUp?.catch(() => undefined);
    const keyId = await this.client.secretStorage.getDefaultKeyId();
    return keyId === null ? null : (this.keys.peek(keyId) ?? null);
  }
}
