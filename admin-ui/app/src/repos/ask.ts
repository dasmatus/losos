/* How the pages ask LosOS Repos: one request to its GraphQL endpoint
 * (backend/src/forge/graph/), signed by the browser's session, or by the
 * token of a person of another box. */

import type { GraphAnswer } from "@/graph/client";
import { readingAddress, served } from "@/graph/reading";
import { mayBeSomeone } from "@/lib/session";

export class GitError extends Error {
  readonly #status: number;

  constructor(status: number, message: string) {
    super(message);
    this.#status = status;
  }

  get status(): number {
    return this.#status;
  }
}

/* Someone of another box has no LosOS Login session here. They sign in
 * with their chat address (`matrixSignIn`), and LosOS Repos hands this page a
 * token of their own, kept in this browser and sent with every call. */
enum Kept {
  ChatToken = "losos-repos-chat-token",
}

export function chatToken(): string | null {
  try {
    return window.localStorage.getItem(Kept.ChatToken);
  } catch {
    return null;
  }
}

/** Throws when the browser keeps nothing. */
export function keepChatToken(token: string): void {
  window.localStorage.setItem(Kept.ChatToken, token);
}

export function dropChatToken(): void {
  try {
    window.localStorage.removeItem(Kept.ChatToken);
  } catch {
    /* nothing kept */
  }
}

/** Told when a call finds the session gone, so the shell can say so. */
let onSignedOut: () => void = () => {};
export function whenSignedOut(f: () => void): void {
  onSignedOut = f;
}

export interface AskOptions {
  signal?: AbortSignal | undefined;
  /** Asks as the person LosOS Login knows, never as one of another box:
   *  no chat token goes along, and a 401 is not told to the shell. A page
   *  outside LosOS Repos asks so, on a box that may not have it: a question
   *  goes as a GET. */
  sessionOnly?: boolean;
  /** With `sessionOnly`: a visitor gets an answer too, so it is asked even
   *  when nobody is signed in. */
  visitors?: boolean;
}

/** Whether LosOS Repos may know who asks. Nobody else gets an answer about
 *  an account, so the page does not ask for them. */
export async function known(signal?: AbortSignal): Promise<boolean> {
  return chatToken() !== null || (await mayBeSomeone(signal));
}

/** Sends a GraphQL request. A refusal of the whole of it is thrown here,
 *  one of a single field where the answer is read (src/graph/client.ts). */
export async function post(body: string, options: AskOptions): Promise<GraphAnswer> {
  const { signal, sessionOnly = false, visitors = false } = options;
  const headers: Record<string, string> = { "Content-Type": "application/json" };
  const token = sessionOnly ? null : chatToken();
  if (token !== null) headers.Authorization = `token ${token}`;
  const reading = sessionOnly ? readingAddress("/repos/api/graphql", body) : null;
  const init: RequestInit = { credentials: "same-origin", cache: "no-store", ...(reading === null ? { method: "POST", headers, body } : {}) };
  if (signal !== undefined) init.signal = signal;
  let res: Response;
  try {
    if (sessionOnly && !visitors && !(await mayBeSomeone(signal))) return { errors: [{ message: "signed out", extensions: { status: 401 } }] };
    res = await fetch(reading ?? "/repos/api/graphql", init);
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") throw error;
    throw new GitError(0, "network");
  }
  // The page itself, where nothing serves this endpoint.
  if (res.ok && !served(res)) throw new GitError(404, "no such service");
  const answer = (await res.json().catch(() => null)) as GraphAnswer | null;
  if (!res.ok) throw refused(res.status, answer?.errors?.[0]?.message ?? res.statusText, options);
  if (answer === null) throw new GitError(502, res.statusText);
  return answer;
}

/** The error a refusal is; a 401 also tells the shell. */
export function refused(status: number, message: string, { sessionOnly = false }: AskOptions): GitError {
  if (status === 401 && !sessionOnly) onSignedOut();
  return new GitError(status, message);
}
