/* Signing this page in to chat, and out again.
 *
 * Nobody types a Matrix password. The person signed in with LosOS Login, and
 * POST /api/chat/session hands this page a device on the box's homeserver
 * for that person (backend/src/chat.rs): lososd is the homeserver's
 * application service and signs the device in for them. Every request the
 * page then makes to /_matrix/ is asked about at nginx again: the LosOS
 * Login cookie must still be valid and name the same person as the token, so
 * signing out of LosOS Login, or being removed from the box, ends chat too.
 *
 * The device ID and its token are kept in localStorage per person, so a
 * reload goes on with the same device and the end-to-end keys in IndexedDB
 * stay its keys. Synapse keeps every token a device was given, so the page
 * asks lososd for a new one only once its own stops working. A device the
 * homeserver no longer has keys for (signed out everywhere, removed and
 * added again) starts over as a new device. */

import {
  ClientEvent,
  createClient,
  HttpApiEvent,
  type MatrixClient,
  SyncState,
} from "matrix-js-sdk";
import { whoami } from "@/graph/box/account";
import { chatPeople, chatSession, chatStatus } from "@/graph/box/chat";
import { getMe, getTag, signInUrl } from "@/lib/api";
import { remembered } from "@/offline/remembered";
import { Ahead, First } from "./ahead";
import { Handover } from "./handover";
import { cryptoPrefix, deviceHasKeys, dropCryptoStore, keptDevice, type SessionReply, storeDevice, storeToken } from "./kept-device";
import { boxNames, rememberBots } from "./model";
import { botsAllowed } from "./bot-filter";
import { SecretKeys } from "./secret-keys";
import { ChatRefused, orRefused } from "./refused";
export { ChatRefused, orRefused } from "./refused";
export type { Refusal } from "./refused";

export { recoveryKeyBytes, SecretKeys } from "./secret-keys";

export interface ChatView {
  available: boolean;
  reason: "up" | "starting" | "off";
  serverName?: string | null;
  federation?: boolean | null;
}

interface MeReply {
  name: string | null;
  displayName: string | null;
}

function deviceName(): string {
  const agent = navigator.userAgent;
  const browser = /Firefox\//.test(agent)
    ? "Firefox"
    : /Edg\//.test(agent)
      ? "Edge"
      : /Chrome\//.test(agent)
        ? "Chrome"
        : /Safari\//.test(agent)
          ? "Safari"
          : "Browser";
  return `LosOS Chat, ${browser}`;
}

async function askSession(device: string | null): Promise<SessionReply> {
  const input = { ...(device !== null ? { device } : {}), deviceName: deviceName() };
  return orRefused(chatSession<SessionReply>({ input }, { anonymous: true }));
}

export interface Signed {
  client: MatrixClient;
  view: ChatView;
  name: string;
  displayName: string;
  /** The secret storage key, held for the session only, so the crypto
   *  can read secrets without asking twice. */
  keys: SecretKeys;
}

/** Everyone's name on this box, for people the homeserver names only by ID. */
async function nameEveryone(): Promise<void> {
  for (const person of await boxPeople().catch(() => [])) boxNames.set(person.userId, person.displayName);
}

/** Assistants only while the box's AI switch lets LosOS Tag run. */
async function assistants(): Promise<Parameters<typeof rememberBots>[0]> {
  const view = await botsAllowed()
    .then((on) => (on ? getTag() : null))
    .catch(() => null);
  return view?.assistants ?? [];
}

/** Sign this page in: who LosOS Login says this is, a device for them, and
 *  a running client with end-to-end encryption. What can be asked before the
 *  last answer is in goes out together. */
export async function signIn(): Promise<Signed> {
  // Before the box has said who this is: who it was here last.
  const seen = getMe()?.name ?? remembered()?.user ?? null;
  const early = seen === null ? null : keptDevice(seen);
  const [named, bots] = [nameEveryone(), assistants()];
  const [me, view] = await Promise.all([
    orRefused(whoami<MeReply>({ anonymous: true })),
    orRefused(chatStatus<ChatView>({ anonymous: true })),
  ]);
  if (me.name === null) throw new ChatRefused("notForYou", "spare key");
  if (!view.available) throw new ChatRefused(view.reason === "off" ? "off" : "starting");

  const kept = me.name === seen ? early : keptDevice(me.name);
  let session = (await kept?.session) ?? null;
  const known = session !== null && (await kept?.hasKeys) === true;
  if (session === null) session = await askSession(kept?.id ?? null);
  if (kept !== null && session.deviceId === kept.id && !known && !(await deviceHasKeys(session))) {
    // The homeserver forgot this device's keys; so does the page.
    await dropCryptoStore(cryptoPrefix(session.userId, kept.id));
    session = await askSession(null);
  }
  storeDevice(me.name, session.deviceId);
  storeToken(me.name, session.accessToken);

  const keys = new SecretKeys();
  const first = known && kept !== null ? kept.ahead : new Ahead(session.accessToken);
  if (!known) first.ask(session.userId);
  const client = createClient({
    baseUrl: window.location.origin,
    accessToken: session.accessToken,
    userId: session.userId,
    deviceId: session.deviceId,
    timelineSupport: true,
    useAuthorizationHeader: true,
    fetchFn: (input, init) => first.fetch(input, init),
    cryptoCallbacks: {
      getSecretStorageKey: ({ keys: wanted }) => keys.get(Object.keys(wanted)),
      cacheSecretStorageKey: (keyId, _info, key) => keys.set(keyId, key),
    },
  });
  await Promise.all([
    named,
    client.initRustCrypto({
      useIndexedDB: true,
      cryptoDatabasePrefix: cryptoPrefix(session.userId, session.deviceId),
    }),
  ]);
  rememberBots(await bots, client.getDomain() ?? "");
  return { client, view, name: me.name, displayName: me.displayName ?? me.name, keys };
}

/** Start syncing; resolves once the first sync has landed. */
export function start(client: MatrixClient): Promise<void> {
  return new Promise((resolve, reject) => {
    const onSync = (state: SyncState): void => {
      if (state === SyncState.Prepared || state === SyncState.Syncing) {
        client.off(ClientEvent.Sync, onSync);
        resolve();
      } else if (state === SyncState.Error && client.getSyncState() === SyncState.Error) {
        // Keeps retrying by itself; the page shows the reconnecting state.
      }
    };
    client.on(ClientEvent.Sync, onSync);
    client.startClient({ initialSyncLimit: First.Limit, lazyLoadMembers: true }).catch(reject);
  });
}

/** The homeserver refused the token: a sign-out in LosOS Login, a removed
 *  person, or a device signed out from elsewhere. */
export function onSignedOut(client: MatrixClient, then: () => void): void {
  client.on(HttpApiEvent.SessionLoggedOut, () => {
    client.stopClient();
    then();
  });
}

export interface BoxPerson {
  userId: string;
  displayName: string;
}

/** Everyone on this box chat can reach (GET /api/chat/people). The
 *  homeserver's own directory lists only people who already share a room. */
export async function boxPeople(): Promise<BoxPerson[]> {
  const answer = await orRefused(chatPeople<{ people: BoxPerson[] }>({ anonymous: true }));
  return answer.people ?? [];
}

/** LosOS Login's page, coming back to chat. */
export function goSignIn(): void {
  window.location.assign(signInUrl());
}

/* One session per page load, for the chat screen (app.tsx) and anything
 * else on the page that needs the client. Leaving the screen for another
 * admin page keeps the client syncing, so coming back is instant and two clients never
 * share one device's crypto store. A homeserver that signs the device out
 * clears it, and the screen, if it is on screen, signs in again. */
let pending: Promise<Signed> | null = null;
let ready: Signed | null = null;
export const signedOutListeners = new Set<() => void>();

/** Signs this page in to chat once and starts the client; later calls get
 *  the same session. */
export function session(): Promise<Signed> {
  if (pending !== null) return pending;
  const attempt: Promise<Signed> = (async () => {
    // A call answered on another page has this browser's Matrix client now.
    await Handover.free();
    const signed = await signIn();
    onSignedOut(signed.client, () => {
      storeToken(signed.name, null);
      if (ready === signed) ready = null;
      if (pending === attempt) pending = null;
      for (const listener of signedOutListeners) listener();
    });
    await start(signed.client);
    ready = signed;
    return signed;
  })();
  pending = attempt;
  attempt.catch(() => {
    if (pending === attempt) pending = null;
  });
  return attempt;
}

/** Let go of the session, for the page that answers a call (handover.ts).
 *  The screens ask for it again, and get it once that call is over. */
export async function letGo(): Promise<void> {
  const signed = await pending?.catch(() => null);
  if (signed === null || signed === undefined || signed !== ready) return;
  signed.client.stopClient();
  ready = null;
  pending = null;
  for (const listener of signedOutListeners) listener();
}

/** The session, once it is up; null before and after. */
export function signedNow(): Signed | null {
  return ready;
}
