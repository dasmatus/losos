/* Made by scripts/graph.ts from backend/graphql/access.graphql: change that. */

export interface AgentTools {
  /** Each one as MCP's tools/list carries it. */
  tools: unknown[];
}

export interface AgentGrants {
  write: boolean;
  admin: boolean;
  secure: boolean;
}

export interface AgentGrantsInput {
  write?: boolean | null;
  admin?: boolean | null;
  secure?: boolean | null;
}

export interface Access {
  /** This box's own OpenPGP key, which the client pins on first contact. */
  hostKey: AccessHostKey;
  keys: AccessKey[];
  tokens: AccessToken[];
}

export interface AccessHostKey {
  fingerprint: string;
}

export interface AccessKey {
  /** 40 hex characters, upper case. */
  fingerprint: string;
  userIds: string[];
  /** Unix seconds, or null when the key does not say. */
  created: number | null;
}

export interface AccessToken {
  id: string;
  name: string;
  /** The fingerprint of the seeded key the token is bound to. */
  fingerprint: string;
  scope: string;
  /** Unix seconds. */
  created: number;
  /** Unix seconds, or null for a token that does not expire. */
  expires: number | null;
  /** Unix seconds, or null for a token never used. */
  lastUsed: number | null;
  /** Who made it and whom it acts as; null for one made with the spare key. */
  owner: string | null;
}

export interface AccessTokenCreated {
  /** `losos_pat_<id>_<secret>`. Shown once, never served again. */
  token: string;
  record: AccessToken;
}

export interface AccessTokenInput {
  name: string;
  fingerprint: string;
  /** read or full. */
  scope: string;
  /** Left out: it does not expire. */
  expiresInDays?: number | null;
}

export interface AccessTokenRevoke {
  revoked: boolean;
}

export interface AccessTokenRevokeInput {
  id: string;
}
