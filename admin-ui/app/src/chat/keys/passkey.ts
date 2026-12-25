/* The chat's own passkey, for this host: made once by the chat page (LosOS
 * Login's passkeys live in Authelia, which hands out no PRF), discoverable,
 * with the WebAuthn PRF extension. It signs nobody in; it is asked only for
 * the 32 bytes its PRF gives over a seal's salt (seal.ts). */

import { Base64Url } from "./seal";

type Bytes = Uint8Array<ArrayBuffer>;

/** Why a passkey gave no PRF bytes. */
export enum PasskeyFailure {
  /** No WebAuthn here, or the authenticator has no PRF. */
  NoPrf = "noPrf",
  /** Refused, cancelled, or wants a click first (Safari). */
  NeedsGesture = "needsGesture",
}

export class PasskeyError extends Error {
  readonly #why: PasskeyFailure;
  get why() { return this.#why; }
  constructor(why: PasskeyFailure, message: string = why) {
    super(message);
    this.#why = why;
  }
}

/** Who the passkey is for. */
export interface PasskeyPerson {
  name: string;
  displayName: string;
}

export class ChatPasskey {
  /** How long a prompt waits for the person, in milliseconds. */
  static readonly #timeout = 120_000;
  static get timeout() { return ChatPasskey.#timeout; }

  /** Whether this page can ask for a passkey at all. */
  static available(): boolean {
    return typeof window !== "undefined" && window.isSecureContext && typeof window.PublicKeyCredential === "function";
  }

  /** Whether the browser says its passkeys can do PRF; true when it does
   *  not say, since then only trying tells. */
  static async hasPrf(): Promise<boolean> {
    if (!ChatPasskey.available()) return false;
    const ask = (PublicKeyCredential as unknown as { getClientCapabilities?: () => Promise<Record<string, boolean>> }).getClientCapabilities;
    if (typeof ask !== "function") return true;
    const said = await ask.call(PublicKeyCredential).catch(() => ({}) as Record<string, boolean>);
    return said["extension:prf"] !== false;
  }

  /** The host a passkey made here belongs to. */
  static rpId(): string {
    return window.location.hostname;
  }

  /** A browser's refusal as one of ours. */
  static failure(error: unknown): PasskeyError {
    if (error instanceof PasskeyError) return error;
    const name = error instanceof DOMException ? error.name : "";
    if (name === "NotSupportedError") return new PasskeyError(PasskeyFailure.NoPrf, String(error));
    return new PasskeyError(PasskeyFailure.NeedsGesture, String(error));
  }

  /** The PRF's first output, or null when the authenticator gave none. */
  static output(credential: PublicKeyCredential): Bytes | null {
    const first = credential.getClientExtensionResults().prf?.results?.first;
    if (first === undefined) return null;
    return new Uint8Array(first instanceof ArrayBuffer ? first : first.buffer.slice(first.byteOffset, first.byteOffset + first.byteLength));
  }

  /** Make the passkey; its PRF bytes too when the authenticator gives them
   *  at once, else null (ask `evaluate` next). */
  static async create(person: PasskeyPerson, salt: Bytes): Promise<{ credentialId: string; prf: Bytes | null }> {
    if (!ChatPasskey.available()) throw new PasskeyError(PasskeyFailure.NoPrf);
    let credential: Credential | null;
    try {
      credential = await navigator.credentials.create({
        publicKey: {
          rp: { id: ChatPasskey.rpId(), name: "LosOS Chat" },
          user: { id: new TextEncoder().encode(`losos-chat:${person.name}`), name: person.name, displayName: person.displayName },
          challenge: crypto.getRandomValues(new Uint8Array(32)),
          pubKeyCredParams: [
            { type: "public-key", alg: -7 },
            { type: "public-key", alg: -257 },
          ],
          authenticatorSelection: { residentKey: "required", userVerification: "required" },
          timeout: ChatPasskey.#timeout,
          extensions: { prf: { eval: { first: salt } } },
        },
      });
    } catch (error) {
      throw ChatPasskey.failure(error);
    }
    if (!(credential instanceof PublicKeyCredential)) throw new PasskeyError(PasskeyFailure.NeedsGesture);
    if (credential.getClientExtensionResults().prf?.enabled !== true) throw new PasskeyError(PasskeyFailure.NoPrf, "the passkey has no PRF");
    return { credentialId: Base64Url.encode(new Uint8Array(credential.rawId)), prf: ChatPasskey.output(credential) };
  }

  /** PRF bytes from whichever of these passkeys the person has here, each
   *  over its own salt; which one answered, and its bytes. */
  static async evaluate(choices: { credentialId: string; salt: Bytes }[]): Promise<{ credentialId: string; prf: Bytes }> {
    const ids = choices.map((c) => Base64Url.decode(c.credentialId));
    if (!ChatPasskey.available() || ids.some((id) => id === null)) throw new PasskeyError(PasskeyFailure.NoPrf);
    let credential: Credential | null;
    try {
      credential = await navigator.credentials.get({
        publicKey: {
          rpId: ChatPasskey.rpId(),
          challenge: crypto.getRandomValues(new Uint8Array(32)),
          allowCredentials: ids.map((id) => ({ type: "public-key" as const, id: id as Bytes })),
          userVerification: "required",
          timeout: ChatPasskey.#timeout,
          extensions: { prf: { evalByCredential: Object.fromEntries(choices.map((c) => [c.credentialId, { first: c.salt }])) } },
        },
      });
    } catch (error) {
      throw ChatPasskey.failure(error);
    }
    if (!(credential instanceof PublicKeyCredential)) throw new PasskeyError(PasskeyFailure.NeedsGesture);
    const prf = ChatPasskey.output(credential);
    if (prf === null) throw new PasskeyError(PasskeyFailure.NoPrf, "the passkey gave no PRF");
    return { credentialId: Base64Url.encode(new Uint8Array(credential.rawId)), prf };
  }
}
