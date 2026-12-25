/* Sealing the chat's secret storage key (the recovery key) with what a
 * passkey gives through the WebAuthn PRF extension: 32 bytes only that
 * passkey makes, turned into an AES-GCM key by HKDF-SHA-256. WebCrypto
 * only. The box keeps the seal (backend/plugins/chatkeys) and cannot open
 * it; the additional data ties a seal to its person, host and passkey. */

type Bytes = Uint8Array<ArrayBuffer>;

/** A seal as the box keeps it; every byte field in base64url. */
export interface Seal {
  version: 1;
  rpId: string;
  credentialId: string;
  salt: string;
  iv: string;
  ciphertext: string;
}

/** base64url without padding, as WebAuthn writes IDs. */
export class Base64Url {
  static encode(bytes: Uint8Array): string {
    let text = "";
    for (const byte of bytes) text += String.fromCharCode(byte);
    return btoa(text).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  }

  static decode(text: string): Bytes | null {
    if (!/^[A-Za-z0-9_-]*$/.test(text)) return null;
    try {
      const plain = atob(text.replace(/-/g, "+").replace(/_/g, "/"));
      return Uint8Array.from(plain, (c) => c.charCodeAt(0));
    } catch {
      return null;
    }
  }
}

/** Why a seal did not open. */
export class SealError extends Error {}

export class KeySeal {
  /** The HKDF info; a new format gets a new one. */
  static readonly #info = new TextEncoder().encode("LosOS chat keys v1");
  static get info() { return KeySeal.#info; }

  /** 32 random bytes: the PRF input, and HKDF's salt. */
  static salt(): Bytes {
    return crypto.getRandomValues(new Uint8Array(32));
  }

  /** The AES-GCM key from a passkey's PRF output and the seal's salt. */
  static async aesKey(prf: Bytes, salt: Bytes): Promise<CryptoKey> {
    const base = await crypto.subtle.importKey("raw", prf, "HKDF", false, ["deriveKey"]);
    return crypto.subtle.deriveKey({ name: "HKDF", hash: "SHA-256", salt, info: KeySeal.#info }, base, { name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"]);
  }

  /** What the tag also covers: who, where and with which passkey. */
  static aad(userId: string, rpId: string, credentialId: string): Bytes {
    return new TextEncoder().encode(`losos-chat-keys v1\n${userId}\n${rpId}\n${credentialId}`);
  }

  /** Seal `key` for `userId` with the passkey's PRF output over `salt`. */
  static async wrap(key: Bytes, prf: Bytes, salt: Bytes, userId: string, rpId: string, credentialId: string): Promise<Seal> {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const aes = await KeySeal.aesKey(prf, salt);
    const sealed = await crypto.subtle.encrypt({ name: "AES-GCM", iv, additionalData: KeySeal.aad(userId, rpId, credentialId) }, aes, key);
    return { version: 1, rpId, credentialId, salt: Base64Url.encode(salt), iv: Base64Url.encode(iv), ciphertext: Base64Url.encode(new Uint8Array(sealed)) };
  }

  /** Open a seal; throws SealError for a wrong passkey or a changed byte. */
  static async unwrap(seal: Seal, prf: Bytes, userId: string): Promise<Bytes> {
    const salt = Base64Url.decode(seal.salt);
    const iv = Base64Url.decode(seal.iv);
    const sealed = Base64Url.decode(seal.ciphertext);
    if (seal.version !== 1 || salt === null || iv === null || sealed === null) throw new SealError("not a seal");
    const aes = await KeySeal.aesKey(prf, salt);
    try {
      const open = await crypto.subtle.decrypt({ name: "AES-GCM", iv, additionalData: KeySeal.aad(userId, seal.rpId, seal.credentialId) }, aes, sealed);
      return new Uint8Array(open);
    } catch {
      throw new SealError("the seal did not open");
    }
  }
}
