/* Made by scripts/graph.ts from backend/src/forge/graph/schema/accounts.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Account, NewToken, Token, TokenInput } from "./accounts-types";

/** The account the caller is. */
export function me<T = Account>(options: AskOptions = {}): Promise<T> {
  return repos.ask("me", "query me { me { id login full_name email is_admin is_bot matrix_id created } }", {}, options);
}

/** The caller's tokens, without their values. */
export function myTokens<T = Token[]>(options: AskOptions = {}): Promise<T> {
  return repos.ask("myTokens", "query myTokens { myTokens { id name scopes last_eight created last_used } }", {}, options);
}

/** An account by its login. */
export function account<T = Account>(given: { login: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("account", "query account($login: String!) { account(login: $login) { id login full_name email is_admin is_bot matrix_id created } }", given, options);
}

/** Makes a token; the answer is the only one that has its value. */
export function tokenCreate<T = NewToken>(given: { input: TokenInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("tokenCreate", "mutation tokenCreate($input: TokenInput!) { tokenCreate(input: $input) { id name scopes last_eight created last_used token } }", given, options);
}

/** Deletes one of the caller's tokens, by its name or its id. */
export function tokenDelete<T = boolean>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("tokenDelete", "mutation tokenDelete($id: String!) { tokenDelete(id: $id) }", given, options);
}
