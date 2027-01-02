/* Made by scripts/graph.ts from backend/src/forge/graph/schema/admin.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Account, NewToken, TokenInput } from "./accounts-types";
import type { AccountInput, EnsuredRepoInput } from "./admin-types";
import type { Repo } from "./repos-types";

/** Every account of the box. */
export function adminAccounts<T = Account[]>(options: AskOptions = {}): Promise<T> {
  return repos.ask("adminAccounts", "query adminAccounts { adminAccounts { id login full_name email is_admin is_bot matrix_id created } }", {}, options);
}

/** Makes sure an account exists, and gives it these details. */
export function adminAccountEnsure<T = Account>(given: { login: string; input: AccountInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("adminAccountEnsure", "mutation adminAccountEnsure($login: String!, $input: AccountInput!) { adminAccountEnsure(login: $login, input: $input) { id login full_name email is_admin is_bot matrix_id created } }", given, options);
}

/** Makes sure an account has a repository of this name. */
export function adminRepoEnsure<T = Repo>(given: { login: string; repo: string; input: EnsuredRepoInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("adminRepoEnsure", "mutation adminRepoEnsure($login: String!, $repo: String!, $input: EnsuredRepoInput!) { adminRepoEnsure(login: $login, repo: $repo, input: $input) { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } }", given, options);
}

/** Makes a token for an account. */
export function adminTokenCreate<T = NewToken>(given: { login: string; input: TokenInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("adminTokenCreate", "mutation adminTokenCreate($login: String!, $input: TokenInput!) { adminTokenCreate(login: $login, input: $input) { id name scopes last_eight created last_used token } }", given, options);
}

/** Deletes an account's token, by its name or its id. */
export function adminTokenDelete<T = boolean>(given: { login: string; name: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("adminTokenDelete", "mutation adminTokenDelete($login: String!, $name: String!) { adminTokenDelete(login: $login, name: $name) }", given, options);
}
