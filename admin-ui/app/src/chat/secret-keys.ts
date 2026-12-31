/** The secret storage key, once a passkey gave it on this page load. */
export class SecretKeys {
  private cached = new Map<string, Uint8Array<ArrayBuffer>>();

  set(keyId: string, key: Uint8Array<ArrayBuffer>): void {
    this.cached.set(keyId, key);
  }

  get(keyIds: string[]): Promise<[string, Uint8Array<ArrayBuffer>] | null> {
    for (const id of keyIds) {
      const key = this.cached.get(id);
      if (key !== undefined) return Promise.resolve([id, key]);
    }
    return Promise.resolve(null);
  }
}
