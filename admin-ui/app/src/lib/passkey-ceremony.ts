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

export async function createPasskey(publicKey: Record<string, unknown>): Promise<unknown> {
  const made = await navigator.credentials.create({ publicKey: creationOptions(publicKey) });
  if (!(made instanceof PublicKeyCredential)) throw new Error("no passkey was made");
  const answer = made.response as AuthenticatorAttestationResponse;
  return {
    id: made.id,
    rawId: toBase64(made.rawId),
    type: made.type,
    response: {
      clientDataJSON: toBase64(answer.clientDataJSON),
      attestationObject: toBase64(answer.attestationObject),
    },
  };
}

export const passkeyBytes = { fromBase64, toBase64 };
