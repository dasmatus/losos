/* The device LosOS Chat had in this browser: its ID and token, kept in
 * localStorage per person, and its end-to-end keys in IndexedDB. */

import { Ahead, userOf } from "./ahead";

export interface SessionReply {
  userId: string;
  accessToken: string;
  deviceId: string;
  homeserver: string;
}

const deviceKey = (name: string): string => `losos-chat-device:${name}`;

function storedDevice(name: string): string | null {
  try {
    return localStorage.getItem(deviceKey(name));
  } catch {
    return null;
  }
}

export function storeDevice(name: string, device: string | null): void {
  try {
    if (device === null) localStorage.removeItem(deviceKey(name));
    else localStorage.setItem(deviceKey(name), device);
  } catch {
    /* a private window: the next load is a new device */
  }
}

const tokenKey = (name: string): string => `losos-chat-token:${name}`;

export function storeToken(name: string, token: string | null): void {
  try {
    if (token === null) localStorage.removeItem(tokenKey(name));
    else localStorage.setItem(tokenKey(name), token);
  } catch {
    /* a private window: the next load asks for a token again */
  }
}

function storedToken(name: string): string | null {
  try {
    return localStorage.getItem(tokenKey(name));
  } catch {
    return null;
  }
}

/** The session of `device` with its own token, while the homeserver (and
 *  nginx's question to LosOS Login) still takes that token. */
async function stillGood(token: string, device: string): Promise<SessionReply | null> {
  const response = await fetch("/_matrix/client/v3/account/whoami", {
    credentials: "same-origin",
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!response.ok) return null;
  const body = (await response.json()) as { user_id?: unknown; device_id?: unknown };
  if (typeof body.user_id !== "string" || body.device_id !== device) return null;
  return { userId: body.user_id, accessToken: token, deviceId: device, homeserver: "/" };
}

export interface KeptDevice {
  id: string;
  ahead: Ahead;
  /** Null when the device has to be signed in anew. */
  session: Promise<SessionReply | null>;
  hasKeys: Promise<boolean>;
}

/** The device this browser had here before. Whether it still works, whether
 *  the homeserver has its keys, and the client's own first questions all go
 *  out at once: a device that works, as nearly every one does, then waits
 *  for the box once. */
export function keptDevice(name: string): KeptDevice | null {
  const id = storedDevice(name);
  if (id === null) return null;
  const token = storedToken(name);
  const ahead = new Ahead(token ?? "");
  if (token === null) return { id, ahead, session: Promise.resolve(null), hasKeys: Promise.resolve(false) };
  const user = userOf(name);
  if (user !== null) ahead.ask(user);
  return {
    id,
    ahead,
    session: stillGood(token, id).catch(() => null),
    hasKeys: user === null ? Promise.resolve(false) : deviceHasKeys({ userId: user, deviceId: id, accessToken: token }).catch(() => false),
  };
}

/** The IndexedDB prefix of one device's end-to-end keys. */
export const cryptoPrefix = (userId: string, deviceId: string): string => `losos-chat:${userId}:${deviceId}`;

export async function dropCryptoStore(prefix: string): Promise<void> {
  if (typeof indexedDB.databases !== "function") return;
  const all = await indexedDB.databases();
  await Promise.all(
    all
      .map((db) => db.name ?? "")
      .filter((name) => name.startsWith(prefix))
      .map(
        (name) =>
          new Promise<void>((resolve) => {
            const ask = indexedDB.deleteDatabase(name);
            ask.onsuccess = ask.onerror = ask.onblocked = () => resolve();
          }),
      ),
  );
}

/** Whether the homeserver still holds this device's identity keys. */
export async function deviceHasKeys(session: Pick<SessionReply, "userId" | "deviceId" | "accessToken">): Promise<boolean> {
  const response = await fetch("/_matrix/client/v3/keys/query", {
    method: "POST",
    headers: { Authorization: `Bearer ${session.accessToken}`, "Content-Type": "application/json" },
    body: JSON.stringify({ device_keys: { [session.userId]: [session.deviceId] } }),
  });
  if (!response.ok) return false;
  const body = (await response.json()) as { device_keys?: Record<string, Record<string, unknown>> };
  return body.device_keys?.[session.userId]?.[session.deviceId] !== undefined;
}
