/* Made by scripts/graph.ts from backend/graphql/user-apps.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { AppData, AppDataOpInput, UserAppCheck, UserAppCheckInput, UserAppRead, UserAppRemove, UserAppSave, UserAppSaveInput, UserApps } from "./user-apps-types";

/** The person's own apps (Your apps), without their code. */
export function userApps<T = UserApps>(options: AskOptions = {}): Promise<T> {
  return box.ask("userApps", "query userApps { userApps { apps { id name summary createdAt updatedAt } limits { apps nameChars sourceBytes dataBytes } } }", {}, options);
}

/** One of Your apps with its source. */
export function userAppRead<T = UserAppRead>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("userAppRead", "query userAppRead($id: String!) { userAppRead(id: $id) { app { prompt source code repo { name state detail } id name summary createdAt updatedAt } } }", given, options);
}

/** Everything one of Your apps keeps. */
export function userAppData<T = AppData>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("userAppData", "query userAppData($id: String!) { userAppData(id: $id) { collections stored } }", given, options);
}

/** One write to an app's data. Answers one key: item, removed, items or value. */
export function userAppDataWrite<T = unknown>(given: { id: string; input: AppDataOpInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("userAppDataWrite", "mutation userAppDataWrite($id: String!, $input: AppDataOpInput!) { userAppDataWrite(id: $id, input: $input) }", given, options);
}

/** Save one of Your apps: a React component in JSX, checked and compiled on the box. */
export function userAppSave<T = UserAppSave>(given: { input: UserAppSaveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("userAppSave", "mutation userAppSave($input: UserAppSaveInput!) { userAppSave(input: $input) { app { prompt source code repo { name state detail } id name summary createdAt updatedAt } problems } }", given, options);
}

/** Check a JSX source the way user_app_save would, and save nothing. */
export function userAppCheck<T = UserAppCheck>(given: { input: UserAppCheckInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("userAppCheck", "mutation userAppCheck($input: UserAppCheckInput!) { userAppCheck(input: $input) { code problems } }", given, options);
}

/** Delete one of Your apps and its data. */
export function userAppRemove<T = UserAppRemove>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("userAppRemove", "mutation userAppRemove($id: String!) { userAppRemove(id: $id) { deleted } }", given, options);
}
