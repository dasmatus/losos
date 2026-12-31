/* Made by scripts/graph.ts from backend/graphql/store.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { StoreInstallInput, StoreInstalled, StoreInstalledList, StoreList, StoreRemoval, StoreShare, StoreShareInput, StoreShareList } from "./store-types";

/** MCP servers the store offers. */
export function storeMcps<T = StoreList>(given: { again?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("storeMcps", "query storeMcps($again: String) { storeMcps(again: $again) { kind items { id kind name summary source publisher author authorUrl verified category installRef iconUrl } total refreshing unread gate { open tier reason message } runAs } }", given, options);
}

/** Docker services the store offers. */
export function storeServices<T = StoreList>(given: { again?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("storeServices", "query storeServices($again: String) { storeServices(again: $again) { kind items { id kind name summary source publisher author authorUrl verified category installRef iconUrl } total refreshing unread gate { open tier reason message } runAs } }", given, options);
}

/** Skills the store offers. */
export function storeSkills<T = StoreList>(given: { sources?: string | null; again?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("storeSkills", "query storeSkills($sources: String, $again: String) { storeSkills(sources: $sources, again: $again) { kind items { id kind name summary source publisher author authorUrl verified category installRef iconUrl } total refreshing unread gate { open tier reason message } runAs } }", given, options);
}

/** The document templates that come with the box. */
export function storeTemplates<T = StoreList>(options: AskOptions = {}): Promise<T> {
  return box.ask("storeTemplates", "query storeTemplates { storeTemplates { kind items { id kind name summary source publisher author authorUrl verified category installRef iconUrl } total refreshing unread gate { open tier reason message } runAs } }", {}, options);
}

/** What was installed from the store, without settings that may hold secrets. */
export function storeInstalled<T = StoreInstalledList>(options: AskOptions = {}): Promise<T> {
  return box.ask("storeInstalled", "query storeInstalled { storeInstalled { items { id itemId kind name source publisher installRef target assistantSlug values installedAt cloudUser cloudPath keptExisting runAs runtime package command } total } }", {}, options);
}

/** What a store share link holds. */
export function storeShareRead<T = StoreShare>(given: { token: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeShareRead", "query storeShareRead($token: String!) { storeShareRead(token: $token) { token mode item { id kind name summary source publisher author authorUrl verified category installRef iconUrl } url repoUrl signature createdAt expiresAt } }", given, options);
}

/** Everything this box has shared from the store. */
export function storeShares<T = StoreShareList>(options: AskOptions = {}): Promise<T> {
  return box.ask("storeShares", "query storeShares { storeShares { shares { token mode item { id kind name summary source publisher author authorUrl verified category installRef iconUrl } url repoUrl signature createdAt expiresAt } total } }", {}, options);
}

/** Install a service, MCP server or skill from the store. */
export function storeInstall<T = StoreInstalled>(given: { input: StoreInstallInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeInstall", "mutation storeInstall($input: StoreInstallInput!) { storeInstall(input: $input) { id itemId kind name source publisher installRef target assistantSlug values installedAt cloudUser cloudPath keptExisting runAs runtime package command } }", given, options);
}

/** Remove something installed from the store. */
export function storeUninstall<T = StoreRemoval>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeUninstall", "mutation storeUninstall($id: String!) { storeUninstall(id: $id) { id deleted } }", given, options);
}

/** Share something from the store with a link anyone holding it can open. */
export function storeShare<T = StoreShare>(given: { input: StoreShareInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeShare", "mutation storeShare($input: StoreShareInput!) { storeShare(input: $input) { token mode item { id kind name summary source publisher author authorUrl verified category installRef iconUrl } url repoUrl signature createdAt expiresAt } }", given, options);
}

/** Revoke a store share link. */
export function storeShareRevoke<T = StoreRemoval>(given: { token: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeShareRevoke", "mutation storeShareRevoke($token: String!) { storeShareRevoke(token: $token) { id deleted } }", given, options);
}
