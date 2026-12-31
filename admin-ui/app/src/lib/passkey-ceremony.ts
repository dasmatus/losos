/* Making a passkey in the browser: the box's options carry binary values as
 * base64url text, which navigator.credentials wants as bytes, and the answer
 * goes back the same way (the shape PublicKeyCredential.toJSON() gives). */

function fromBase64(text: string): Uint8Array<ArrayBuffer> {
  const plain = text.replace(/-/g, "+").replace(/_/g, "/");
  const padded = plain + "=".repeat((4 - (plain.length % 4)) % 4);
  return Uint8Array.from(atob(padded), (c) => c.charCodeAt(0));
}

function toBase64(buffer: ArrayBuffer): string {
  let text = "";
  for (const byte of new Uint8Array(buffer)) text += String.fromCharCode(byte);
  return btoa(text).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

interface Described {
  id: string;
  type: string;
}

function creationOptions(publicKey: Record<string, unknown>): PublicKeyCredentialCreationOptions {
  const options = publicKey as unknown as Omit<PublicKeyCredentialCreationOptions, "challenge" | "user" | "excludeCredentials"> & {
    challenge: string;
    user: { id: string; name: string; displayName: string };
    excludeCredentials?: Described[];
  };
  return {
    ...options,
    challenge: fromBase64(options.challenge),
    user: { ...options.user, id: fromBase64(options.user.id) },
    excludeCredentials: (options.excludeCredentials ?? []).map((key) => ({
      type: "public-key" as const,
      id: fromBase64(key.id),
    })),
  };
}

/** A passkey the browser just made. */
export interface MadePasskey {
  /** The answer the box checks and keeps. */
  answer: unknown;
  id: string;
  /** The WebAuthn PRF's bytes over the salt asked for, when the
   *  authenticator gives them at once. */
  prf: Uint8Array<ArrayBuffer> | null;
}

/** PRF bytes out of a browser's answer, however it holds them. */
export function prfOutput(credential: PublicKeyCredential): Uint8Array<ArrayBuffer> | null {
  const first = credential.getClientExtensionResults().prf?.results?.first;
  if (first === undefined) return null;
  return new Uint8Array(first instanceof ArrayBuffer ? first : first.buffer.slice(first.byteOffset, first.byteOffset + first.byteLength));
}

/** Makes a passkey, and asks for its PRF bytes over `salt` when given one. */
export async function createPasskey(publicKey: Record<string, unknown>, salt?: Uint8Array<ArrayBuffer>): Promise<MadePasskey> {
  const options = creationOptions(publicKey);
  if (salt !== undefined) options.extensions = { ...options.extensions, prf: { eval: { first: salt } } };
  const made = await navigator.credentials.create({ publicKey: options });
  if (!(made instanceof PublicKeyCredential)) throw new Error("no passkey was made");
  const reply = made.response as AuthenticatorAttestationResponse;
  const answer = {
    id: made.id,
    rawId: toBase64(made.rawId),
    type: made.type,
    response: {
      clientDataJSON: toBase64(reply.clientDataJSON),
      attestationObject: toBase64(reply.attestationObject),
    },
  };
  return { answer, id: toBase64(made.rawId), prf: prfOutput(made) };
}

export const passkeyBytes = { fromBase64, toBase64 };
