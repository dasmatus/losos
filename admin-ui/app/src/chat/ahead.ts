/* The Matrix client asks its first questions one after the other: what the
 * homeserver speaks, the notification rules, the filter it made last time,
 * then everything new. Each is known beforehand, so they are asked together
 * while its keys are being opened, and the client gets the answers when it
 * comes to them. Any other request goes out as it is. */

enum Filter {
  /** Where matrix-js-sdk keeps the ID of its filter (store/memory.js). */
  Key = "mxjssdk_memory_filter_FILTER_SYNC_",
}

/** How the client starts; its first sync names these in the address. */
export enum First {
  /** Messages of each room. */
  Limit = 30,
}

function filterKeys(): string[] {
  try {
    return Object.keys(localStorage).filter((key) => key.startsWith(Filter.Key));
  } catch {
    return [];
  }
}

/** The Matrix ID `name` had when this browser last synced as them. */
export function userOf(name: string): string | null {
  const key = filterKeys().find((one) => one.startsWith(`${Filter.Key}@${name}:`));
  return key === undefined ? null : key.slice(Filter.Key.length);
}

function filterOf(userId: string): string | null {
  try {
    return localStorage.getItem(Filter.Key + userId);
  } catch {
    return null;
  }
}

/** The address without what differs each time it is asked. */
function same(address: string): string {
  const url = new URL(address, window.location.origin);
  url.searchParams.delete("_cacheBuster");
  url.searchParams.sort();
  return url.href;
}

/** `answer`, unless the client gives up on it first. */
function unlessGivenUp(answer: Promise<Response>, signal: AbortSignal | null | undefined): Promise<Response> {
  if (signal === null || signal === undefined) return answer;
  const { promise, reject } = Promise.withResolvers<never>();
  const stop = (): void => reject(signal.reason);
  if (signal.aborted) stop();
  signal.addEventListener("abort", stop, { once: true });
  return Promise.race([answer, promise]);
}

export class Ahead {
  readonly #token: string;
  readonly #asked = new Map<string, Promise<Response>>();

  constructor(token: string) {
    this.#token = token;
  }

  /** Send the client's first questions for `userId`. */
  ask(userId: string): void {
    const filter = filterOf(userId);
    this.#get("/_matrix/client/versions");
    this.#get("/_matrix/client/v3/pushrules/");
    if (filter !== null) this.#get(`/_matrix/client/v3/user/${encodeURIComponent(userId)}/filter/${encodeURIComponent(filter)}`);
    const first = JSON.stringify({ room: { state: { lazy_load_members: true }, timeline: { limit: First.Limit } } });
    this.#get(`/_matrix/client/v3/sync?${new URLSearchParams({ filter: first, timeout: "0", use_state_after: "true" }).toString()}`);
  }

  /* nginx asks LosOS Login about every homeserver request, so the sign-in
   * cookie has to travel with them; the SDK's own fetch leaves it out. */
  fetch(input: Parameters<typeof globalThis.fetch>[0], init?: RequestInit): Promise<Response> {
    const method = init?.method ?? "GET";
    const key = method === "GET" && !(input instanceof Request) ? same(String(input)) : null;
    const asked = key === null ? undefined : this.#asked.get(key);
    if (key === null || asked === undefined) return globalThis.fetch(input, { ...init, credentials: "same-origin" });
    // Once: the next time the client wants to know what is so by then.
    this.#asked.delete(key);
    return unlessGivenUp(asked, init?.signal);
  }

  #get(address: string): void {
    const answer = fetch(address, { headers: { Authorization: `Bearer ${this.#token}` }, credentials: "same-origin", cache: "no-store" });
    // The client hears of a failure when it asks; until then nobody has to.
    answer.catch(() => undefined);
    this.#asked.set(same(address), answer);
  }
}
