/* An admin's way into the gateway's page: the name and the password, then the
 * code (edge/registrar/src/server/manage/sign_in.rs). Nobody is signed in yet,
 * so these three calls are not GraphQL. The token a session gets is kept and
 * sent the way the manage key is. */

import type { VouchingBox } from "@/graph/manage/admins-types";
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
  const token = getToken();
  const headers: Record<string, string> = body === undefined ? {} : { "Content-Type": "application/json" };
  if (token !== null) headers.Authorization = `Bearer ${token}`;
  const response = await fetch(`/manage/api/${path}`, {
    method: body === undefined ? "GET" : "POST",
    headers,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (response.status === 204) return undefined as T;
  if (!response.ok) throw new ApiError(response.status, await response.text());
  return (await response.json()) as T;
}

/** Whom the gateway lets in. */
export interface Entrance {
  /** It has admins, so it asks for a name. */
  named: boolean;
  /** It has none, and waits to be set up (src/manage/setup/). */
  setup: boolean;
  /** The boxes an admin can sign in through now (through-box.tsx). */
  boxes: VouchingBox[];
}

/** An edge of an older release says nothing about a setup. */
export async function entrance(): Promise<Entrance> {
  const said = await call<Partial<Entrance>>("sign-in");
  return { named: said.named === true, setup: said.setup === true, boxes: said.boxes ?? [] };
}

/** The page on the box `id` where an admin confirms who they are. */
export function askBox(id: string): Promise<{ url: string }> {
  return call("sign-in/box", { id });
}

/** What a box answered, in exchange for a session, or for the link an admin
 *  who is signed in asked for. */
export function giveApproval(answer: { ask: string; approval: string; account: string }): Promise<{ token?: string; linked?: string }> {
  return call("sign-in/box/approval", answer);
}

/** What the setup gives the first admin: a sign-in begun, and the manage key. */
export interface FirstAdmin extends Ticket {
  key: string;
}

/** Whether `code` is the one on the gateway's screen; throws when it is not. */
export function checkSetupCode(code: string): Promise<void> {
  return call("setup/code", { code });
}

export function makeFirstAdmin(code: string, name: string, password: string): Promise<FirstAdmin> {
  return call("setup", { code, name, password });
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
