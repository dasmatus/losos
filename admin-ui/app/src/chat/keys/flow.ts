/* What chat does with the keys: on the first device it makes one, seals it
 * with the passkey the person signs in with (passkey.ts, seal.ts) and keeps
 * the seal on the box before it sets up cross-signing, secret storage and the
 * key backup with it. On another device one passkey prompt opens the seal and
 * unlocks everything. A device unlocked some other way gets a seal later. */

import type { MatrixClient } from "matrix-js-sdk";
import type { SecretKeys } from "../session";
import { ExtraKey } from "./extra-key";
import { type AskPasskey, ChatPasskey, type PasskeyAnswer } from "./passkey";
import { Base64Url, KeySeal, SealError } from "./seal";
import { KeyStore } from "./store";

type Bytes = Uint8Array<ArrayBuffer>;

export class ChatKeys {
  private readonly client: MatrixClient;
  private readonly keys: SecretKeys;
  /** The first set-up while it runs, so an unlock asked for meanwhile waits. */
  private settingUp: Promise<void> | null = null;

  constructor(client: MatrixClient, keys: SecretKeys) {
    this.client = client;
    this.keys = keys;
  }

  private crypto() {
    const crypto = this.client.getCrypto();
    if (crypto === undefined) throw new Error("chat has no encryption on this page");
    return crypto;
  }

  /** First device: a storage key, sealed and kept before it is used. */
  async setUp(ask: AskPasskey): Promise<void> {
    this.settingUp = this.makeKeys(ask);
    try {
      await this.settingUp;
    } finally {
      this.settingUp = null;
    }
  }

  private async makeKeys(ask: AskPasskey): Promise<void> {
    const crypto = this.crypto();
    const made = await crypto.createRecoveryKeyFromPassphrase();
    const salt = KeySeal.salt();
    await this.keep(made.privateKey, salt, await ask(salt), true);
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

  /** Seal `key` with a passkey's answer over `salt` and keep the seal. */
  private async keep(key: Bytes, salt: Bytes, answer: PasskeyAnswer, fresh: boolean): Promise<void> {
    const seal = await KeySeal.wrap(key, answer.prf, salt, this.client.getSafeUserId(), ChatPasskey.rpId(), answer.credentialId);
    await KeyStore.save(seal, fresh);
  }

  /** An unlocked device: let one more passkey open the messages. A key this
   *  page no longer holds stays as it is, and a second one goes beside it. */
  async adopt(ask: AskPasskey): Promise<void> {
    const salt = KeySeal.salt();
    const answer = await ask(salt);
    const key = (await this.held()) ?? (await new ExtraKey(this.client, this.keys).add());
    await this.keep(key, salt, answer, false);
  }

  /** The passkeys the person signs in with that open no seal yet, on this
   *  host or on the one they belong to. */
  async unsealed(): Promise<string[]> {
    const [mine, seals] = await Promise.all([ChatPasskey.mine(), KeyStore.list()]);
    return mine.filter((id) => !seals.some((seal) => seal.credentialId === id));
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
    const keyId = await ExtraKey.idOf(this.client, key);
    if (keyId === null) return false;
    this.keys.set(keyId, key);
    // Takes the cross-signing keys out of secret storage and signs this device.
    await crypto.bootstrapCrossSigning({});
    await crypto.loadSessionBackupPrivateKeyFromSecretStorage().catch(() => undefined);
    if ((await crypto.checkKeyBackupAndEnable()) !== null) await crypto.restoreKeyBackup().catch(() => undefined);
    return true;
  }

  /** A key to the secret storage, while this page load holds one. A set-up
   *  still running stores it last, after the device already reads as ready. */
  async held(): Promise<Bytes | null> {
    await this.settingUp?.catch(() => undefined);
    const found = await this.keys.get(await ExtraKey.ids(this.client));
    return found === null ? null : found[1];
  }
}
