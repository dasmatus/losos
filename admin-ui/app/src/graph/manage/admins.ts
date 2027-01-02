/* Made by scripts/graph.ts from edge/graph/graphql-manage/admins.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { AdminAddInput, AdminBoxInput, AdminPasswordInput, BoxApproval, GatewayAdmins } from "./admins-types";

/** Everyone who may sign in to this gateway by name. */
export function admins<T = GatewayAdmins>(options: AskOptions = {}): Promise<T> {
  return manage.ask("admins", "query admins { admins { you admins { name secondFactor addedAt addedBy box } boxes { id name } } }", {}, options);
}

/** Add an admin. They set up an authenticator app at their first sign-in. */
export function adminAdd<T = GatewayAdmins>(given: { input: AdminAddInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("adminAdd", "mutation adminAdd($input: AdminAddInput!) { adminAdd(input: $input) { you admins { name secondFactor addedAt addedBy box } boxes { id name } } }", given, options);
}

/** Take an admin off, and end their sessions. */
export function adminRemove<T = GatewayAdmins>(given: { name: string }, options: AskOptions = {}): Promise<T> {
  return manage.ask("adminRemove", "mutation adminRemove($name: String!) { adminRemove(name: $name) { you admins { name secondFactor addedAt addedBy box } boxes { id name } } }", given, options);
}

/** Give an admin a new password, and end their sessions. */
export function adminPassword<T = GatewayAdmins>(given: { name: string; input: AdminPasswordInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("adminPassword", "mutation adminPassword($name: String!, $input: AdminPasswordInput!) { adminPassword(name: $name, input: $input) { you admins { name secondFactor addedAt addedBy box } boxes { id name } } }", given, options);
}

/** Start linking your account on a box: its page asks you to confirm. */
export function adminBoxLink<T = BoxApproval>(given: { input: AdminBoxInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("adminBoxLink", "mutation adminBoxLink($input: AdminBoxInput!) { adminBoxLink(input: $input) { url } }", given, options);
}

/** From now on you sign in with your password and code only. */
export function adminBoxUnlink<T = GatewayAdmins>(options: AskOptions = {}): Promise<T> {
  return manage.ask("adminBoxUnlink", "mutation adminBoxUnlink { adminBoxUnlink { you admins { name secondFactor addedAt addedBy box } boxes { id name } } }", {}, options);
}
