/* LosOS Login's own second factors (losos-login, backend/src/signon/manage/):
 * listed, added and removed under /auth/api/. Each change
 * needs the password typed again in the last five minutes; a refusal names
 * its reason ("elevation", "secondFactor", "refused", "banned", ...). */

import { createPasskey, type MadePasskey } from "@/lib/passkey-ceremony";

export interface OwnPasskey {
  id: string;
  label: string;
  created: number;
  used: number | null;
}

export interface OwnFactors {
  /** When the authenticator app was added, or null. */
  app: number | null;
  passkeys: OwnPasskey[];
  /** Whether this box can keep an authenticator app. */
  appAvailable: boolean;
  /** Until when changes are open, in seconds since 1970, or null. */
  elevatedUntil: number | null;
}

export interface NewApp {
  secret: string;
  uri: string;
}

export class LoginRefusal extends Error {
  readonly #status: number;
  get status() { return this.#status; }
  readonly #reason: string;
  get reason() { return this.#reason; }
  constructor(status: number, reason: string) {
    super(`LosOS Login refused (${status}${reason ? `, ${reason}` : ""})`);
    this.#status = status;
    this.#reason = reason;
  }
}

interface Envelope<T> {
  status?: string;
  data?: T & { reason?: string };
}

async function ask<T>(path: string, method = "GET", body?: unknown): Promise<T> {
  const init: RequestInit = { method, credentials: "same-origin", headers: { accept: "application/json" } };
  if (body !== undefined) {
    init.headers = { accept: "application/json", "content-type": "application/json" };
    init.body = JSON.stringify(body);
  }
  const reply = await fetch(path, init);
  const answer = (await reply.json().catch(() => ({}))) as Envelope<T>;
  if (!reply.ok || answer.status !== "OK") {
    throw new LoginRefusal(reply.status, answer.data?.reason ?? "");
  }
  return (answer.data ?? {}) as T;
}

export function getOwnFactors(): Promise<OwnFactors> {
  return ask<OwnFactors>("/auth/api/user/factors");
}

/** Type the password again; changes stay open until the time it returns. */
export async function confirmPassword(password: string): Promise<number> {
  const answer = await ask<{ elevatedUntil: number }>("/auth/api/user/session/elevation", "POST", { password });
  return answer.elevatedUntil;
}

export async function beginApp(): Promise<NewApp> {
  const answer = await ask<{ base32_secret: string; otpauth_url: string }>(
    "/auth/api/secondfactor/totp/register",
    "PUT",
  );
  return { secret: answer.base32_secret, uri: answer.otpauth_url };
}

export async function confirmApp(code: string): Promise<void> {
  await ask("/auth/api/secondfactor/totp/register", "POST", { token: code });
}

export async function removeApp(): Promise<void> {
  await ask("/auth/api/secondfactor/totp", "DELETE");
}

/** The whole ceremony: options from the box, the browser's dialog, back.
 *  With `salt`, the new passkey's PRF bytes over it come along. */
export async function addPasskey(label: string, salt?: Uint8Array<ArrayBuffer>): Promise<MadePasskey> {
  const options = await ask<{ publicKey: Record<string, unknown> }>(
    "/auth/api/secondfactor/webauthn/credential/register",
  );
  const made = await createPasskey(options.publicKey, salt);
  await ask("/auth/api/secondfactor/webauthn/credential/register", "POST", { description: label, response: made.answer });
  return made;
}

export async function removePasskey(id: string): Promise<void> {
  await ask(`/auth/api/secondfactor/webauthn/credential/${encodeURIComponent(id)}`, "DELETE");
}

/** Whether this browser can make a passkey at all. */
export function passkeysSupported(): boolean {
  return typeof window !== "undefined" && "PublicKeyCredential" in window && !!navigator.credentials;
}
