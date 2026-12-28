/* Made by scripts/graph.ts from backend/graphql/access.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Access, AccessTokenCreated, AccessTokenInput, AccessTokenRevoke, AccessTokenRevokeInput, AgentGrants, AgentGrantsInput, AgentTools } from "./access-types";

/** The tools this box offers the person's AI tools, with what each changes. */
export function agentTools<T = AgentTools>(options: AskOptions = {}): Promise<T> {
  return box.ask("agentTools", "query agentTools { agentTools { tools } }", {}, options);
}

/** What the person lets their AI tools do. */
export function agentGrants<T = AgentGrants>(options: AskOptions = {}): Promise<T> {
  return box.ask("agentGrants", "query agentGrants { agentGrants { write admin secure } }", {}, options);
}

/** The box's key, the seeded keys and the personal access tokens, without their values: a person's own, an administrator's everyone's. */
export function accessTokens<T = Access>(options: AskOptions = {}): Promise<T> {
  return box.ask("accessTokens", "query accessTokens { accessTokens { hostKey { fingerprint } keys { fingerprint userIds created } tokens { id name fingerprint scope created expires lastUsed owner } } }", {}, options);
}

/** Changes what the person lets their AI tools do; what is left out stays. */
export function agentGrantsSet<T = AgentGrants>(given: { input: AgentGrantsInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("agentGrantsSet", "mutation agentGrantsSet($input: AgentGrantsInput!) { agentGrantsSet(input: $input) { write admin secure } }", given, options);
}

/** Makes a personal access token, shown this once. */
export function accessTokenCreate<T = AccessTokenCreated>(given: { input: AccessTokenInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("accessTokenCreate", "mutation accessTokenCreate($input: AccessTokenInput!) { accessTokenCreate(input: $input) { token record { id name fingerprint scope created expires lastUsed owner } } }", given, options);
}

/** Revoke one personal access token at once. */
export function accessTokenRevoke<T = AccessTokenRevoke>(given: { input: AccessTokenRevokeInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("accessTokenRevoke", "mutation accessTokenRevoke($input: AccessTokenRevokeInput!) { accessTokenRevoke(input: $input) { revoked } }", given, options);
}
