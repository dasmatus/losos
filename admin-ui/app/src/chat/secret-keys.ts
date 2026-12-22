import { decodeRecoveryKey } from "matrix-js-sdk/lib/crypto-api";

/** The secret storage key, once a passkey or the person gave it on this
 *  page load. */
export class SecretKeys {
  private cached = new Map<string, Uint8Array<ArrayBuffer>>();

  set(keyId: string, key: Uint8Array<ArrayBuffer>): void {
    this.cached.set(keyId, key);
  }

  peek(keyId: string): Uint8Array<ArrayBuffer> | undefined {
    return this.cached.get(keyId);
  }

  get(keyIds: string[]): Promise<[string, Uint8Array<ArrayBuffer>] | null> {
    for (const id of keyIds) {
      const key = this.cached.get(id);
      if (key !== undefined) return Promise.resolve([id, key]);
    }
    return Promise.resolve(null);
  }
}

/** A typed recovery key, as the secret storage key it encodes. */
export function recoveryKeyBytes(text: string): Uint8Array<ArrayBuffer> | null {
  try {
    return decodeRecoveryKey(text.trim());
  } catch {
    return null;
  }
}
