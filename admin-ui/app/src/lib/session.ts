/* Whether LosOS Login knows this browser. The session cookie is out of a
 * page's reach, and the GraphQL APIs refuse whoever it does not name with a
 * 401, so a page asks LosOS Login itself first: its state route answers
 * everyone. */

export enum Session {
  Someone,
  Nobody,
  /** LosOS Login is starting, so nobody is let in for now. */
  Starting,
  /** This box has no LosOS Login to say. */
  Unsaid,
}

enum Route {
  State = "/auth/api/state",
  LoginHealth = "/auth/api/health",
  BoxHealth = "/api/health",
}

let last: Session | null = null;
/** The question on its way, which everyone who needs its answer shares. */
let asking: Promise<Session> | null = null;

/** What LosOS Login has just been seen to say. */
export function noteSession(session: Session): void {
  last = session;
}

async function ask(signal: AbortSignal | undefined): Promise<Session> {
  const init: RequestInit = { cache: "no-store", credentials: "same-origin", ...(signal === undefined ? {} : { signal }) };
  if (window.isSecureContext === false) {
    // The cookie never travels over plain http. Still throws when the box is
    // out of reach, which offline mode goes by.
    await fetch(Route.BoxHealth, init);
    return Session.Nobody;
  }
  const response = await fetch(Route.State, init);
  if (response.status >= 500) return Session.Starting;
  const said = (await response.json().catch(() => null)) as { data?: { username?: unknown } | null } | null;
  const name = said?.data?.username;
  if (typeof name !== "string") return Session.Unsaid;
  return name === "" ? Session.Nobody : Session.Someone;
}

/** Who LosOS Login says is here, asked now. Throws when the box is out of
 *  reach. */
export async function sessionHere(signal?: AbortSignal): Promise<Session> {
  const session = await ask(signal);
  noteSession(session);
  return session;
}

/** Whether a question only LosOS Login's cookie opens can have an answer.
 *  The last word counts, unless LosOS Login was still starting. */
export async function mayBeSomeone(): Promise<boolean> {
  if (last === null || last === Session.Starting) {
    asking ??= sessionHere().finally(() => {
      asking = null;
    });
    await asking;
  }
  const session = last;
  return session === Session.Someone || session === Session.Unsaid;
}

/** Whether the box's sign-in page answers. LosOS Login starts after the box
 *  does, and until it answers nginx says 502; the sign-in dialog waits with
 *  a spinner rather than send anyone to an error page. */
export async function signInPageReady(signal?: AbortSignal): Promise<boolean> {
  try {
    const init: RequestInit = { cache: "no-store" };
    if (signal !== undefined) init.signal = signal;
    const response = await fetch(Route.LoginHealth, init);
    return response.ok;
  } catch {
    return false;
  }
}
