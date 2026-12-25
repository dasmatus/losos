/* Made by scripts/graph.ts from backend/graphql-cloud/account.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { AppPassword, AppPasswordCreateInput, Collections, Connection, ConnectionGranted, Devices, Me, Trash, TrashEmptied, TrashInput } from "./account-types";
import type { Entry } from "./files-types";

/** Who is signed in, and how much space their files take. */
export function me<T = Me>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("me", "query me { me { login name email used free product } }", {}, options);
}

/** What is in the trash, and after how many days it goes for good. */
export function trash<T = Trash>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("trash", "query trash { trash { entries { id original name dir size deleted } days } }", {}, options);
}

/** The devices signed in with an app password. */
export function devices<T = Devices>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("devices", "query devices { devices { devices { id name created lastUsed } } }", {}, options);
}

/** The app that asks to be let in, by the token in its address. */
export function connection<T = Connection>(given: { token: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("connection", "query connection($token: String!) { connection(token: $token) { client created granted } }", given, options);
}

/** The person's calendars and address books, with how much is in each. */
export function collections<T = Collections>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("collections", "query collections { collections { collections { kind uri name color components count } } }", {}, options);
}

/** Takes something out of the trash. */
export function trashRestore<T = Entry>(given: { input: TrashInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("trashRestore", "mutation trashRestore($input: TrashInput!) { trashRestore(input: $input) { id path name dir size mtime etag mime checksum favorite } }", given, options);
}

/** Deletes one thing in the trash for good. */
export function trashDelete<T = boolean>(given: { input: TrashInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("trashDelete", "mutation trashDelete($input: TrashInput!) { trashDelete(input: $input) }", given, options);
}

/** Deletes everything in the trash for good. */
export function trashEmpty<T = TrashEmptied>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("trashEmpty", "mutation trashEmpty { trashEmpty { deleted } }", {}, options);
}

/** Signs a device out: its app password stops working. */
export function deviceRevoke<T = boolean>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("deviceRevoke", "mutation deviceRevoke($id: Int!) { deviceRevoke(id: $id) }", given, options);
}

/** Lets the app that asks in. */
export function connectionGrant<T = ConnectionGranted>(given: { token: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("connectionGrant", "mutation connectionGrant($token: String!) { connectionGrant(token: $token) { granted } }", given, options);
}

/** Makes an app password for a phone app that opened its own page. Shown this once. */
export function appPasswordCreate<T = AppPassword>(given: { input: AppPasswordCreateInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("appPasswordCreate", "mutation appPasswordCreate($input: AppPasswordCreateInput!) { appPasswordCreate(input: $input) { server login appPassword } }", given, options);
}
