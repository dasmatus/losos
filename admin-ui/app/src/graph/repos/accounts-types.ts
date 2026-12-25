/* Made by scripts/graph.ts from backend/src/forge/graph/schema/accounts.graphql: change that. */

export interface Account {
  id: number;
  login: string;
  full_name: string;
  /** Empty unless the caller is this account or an administrator. */
  email: string;
  is_admin: boolean;
  is_bot: boolean;
  /** The chat address of a person of another box. */
  matrix_id: string | null;
  created: string;
}

export interface Login {
  login: string;
  is_bot: boolean | null;
  full_name: string | null;
}

export interface Token {
  id: number;
  name: string;
  scopes: string[];
  last_eight: string;
  created: string;
  last_used: string | null;
}

export interface NewToken {
  id: number;
  name: string;
  scopes: string[];
  last_eight: string;
  created: string;
  last_used: string | null;
  /** The token itself. */
  token: string;
}

export interface TokenInput {
  name: string;
  /** `read:repository`, `write:issue` and their like. */
  scopes: string[];
  /** Take the place of a token of the same name. */
  replace?: boolean | null;
}
