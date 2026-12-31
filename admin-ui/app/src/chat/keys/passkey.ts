/* The person's LosOS Login passkeys, asked for the 32 bytes the WebAuthn PRF
 * extension gives over a seal's salt (seal.ts). Chat makes no passkey of its
 * own: the one that signs the person in opens their messages. A passkey made
 * before LosOS Login asked for PRF may give none. */

import { addPasskey, getOwnFactors } from "@/lib/login-factors";
import { prfOutput } from "@/lib/passkey-ceremony";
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

/** Which passkey answered, and its PRF bytes. */
export interface PasskeyAnswer {
  credentialId: string;
  prf: Bytes;
}

/** Gets a passkey's answer over a new seal's salt. */
export type AskPasskey = (salt: Bytes) => Promise<PasskeyAnswer>;

export class ChatPasskey {
  /** How long a prompt waits for the person, in milliseconds. */
  static readonly #timeout = 120_000;
  static get timeout() { return ChatPasskey.#timeout; }

  /** Whether this page can ask for a passkey at all. */
  static available(): boolean {
    return typeof window !== "undefined" && window.isSecureContext && typeof window.PublicKeyCredential === "function";
  }

  /** The host this page's passkeys belong to. */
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

  /** The IDs of the passkeys this person signs in with. */
  static async mine(): Promise<string[]> {
    return (await getOwnFactors()).passkeys.map((key) => key.id);
  }

  /** Asks for one of these passkeys. */
  static use(ids: string[], salt: Bytes): Promise<PasskeyAnswer> {
    return ChatPasskey.evaluate(ids.map((credentialId) => ({ credentialId, salt })));
  }

  /** Adds a passkey to the person's sign-in, then takes its answer. LosOS
   *  Login may want the password first: a LoginRefusal, "elevation". */
  static async add(salt: Bytes): Promise<PasskeyAnswer> {
    if (!ChatPasskey.available()) throw new PasskeyError(PasskeyFailure.NoPrf);
    const made = await addPasskey("", salt).catch((error: unknown) => {
      throw error instanceof DOMException ? ChatPasskey.failure(error) : error;
    });
    if (made.prf !== null) return { credentialId: made.id, prf: made.prf };
    return ChatPasskey.evaluate([{ credentialId: made.id, salt }]);
  }

  /** PRF bytes from whichever of these passkeys the person has here, each
   *  over its own salt; which one answered, and its bytes. */
  static async evaluate(choices: { credentialId: string; salt: Bytes }[]): Promise<PasskeyAnswer> {
    const ids = choices.map((c) => Base64Url.decode(c.credentialId));
    if (!ChatPasskey.available() || ids.length === 0 || ids.some((id) => id === null)) throw new PasskeyError(PasskeyFailure.NoPrf);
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
    const prf = prfOutput(credential);
    if (prf === null) throw new PasskeyError(PasskeyFailure.NoPrf, "the passkey gave no PRF");
    return { credentialId: Base64Url.encode(new Uint8Array(credential.rawId)), prf };
  }
}
