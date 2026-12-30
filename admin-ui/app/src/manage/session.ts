/* An admin's way into the gateway's page: the name and the password, then the
 * code (edge/registrar/src/server/manage/sign_in.rs). Nobody is signed in yet,
 * so these three calls are not GraphQL. The token a session gets is kept and
 * sent the way the manage key is. */

import { ApiError, dropToken, getToken } from "@/lib/api";

/** The authenticator app to set up, at a first sign-in. */
export interface NewApp {
  secret: string;
  uri: string;
}

export interface Ticket {
  ticket: string;
  app: NewApp | null;
}

async function call<T>(path: string, body?: object): Promise<T> {
  const response = await fetch(`/manage/api/${path}`, {
    method: body === undefined ? "GET" : "POST",
    headers: body === undefined ? undefined : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!response.ok) throw new ApiError(response.status, await response.text());
  return (await response.json()) as T;
}

/** Whether the gateway has admins, or only its manage key. */
export async function hasAdmins(): Promise<boolean> {
  return (await call<{ named: boolean }>("sign-in")).named;
}

export function givePassword(name: string, password: string): Promise<Ticket> {
  return call("sign-in", { name, password });
}

export function giveCode(ticket: string, code: string): Promise<{ name: string; token: string }> {
  return call("sign-in/code", { ticket, code });
}

/** Ends the session on the gateway too. The manage key has none to end. */
export function signOut(): void {
  const token = getToken();
  dropToken();
  if (token === null) return;
  const headers = { Authorization: `Bearer ${token}` };
  void fetch("/manage/api/session", { method: "DELETE", headers }).catch(() => undefined);
}
