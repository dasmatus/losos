/* Made by scripts/graph.ts from backend/graphql/mail-keys.graphql: change that. */

export interface GetMailKey {
  key: MailOwnKey | null;
}

export interface MailOwnKey {
  fingerprint: string;
  userIds: string[];
  /** Unix seconds. */
  created: number;
  publicKey: string;
  /** The private key, locked with the person's passphrase. */
  lockedKey: string;
  /** What the box sealed the locked key to, or null without a store. */
  sealed: string | null;
  /** Where the box's Web Key Directory publishes the public key. */
  wkd: string;
}

export interface PutMailKey {
  key: MailOwnKey;
}

export interface PutMailKeyInput {
  publicKey: string;
  lockedKey: string;
}

export interface MailKeyForget {
  /** Always null: the key is gone. */
  key: MailOwnKey | null;
}

export interface MailFindKeys {
  email: string;
  keys: MailFoundKey[];
}

export interface MailFoundKey {
  source: string;
  fingerprint: string;
  userIds: string[];
  created: number;
  publicKey: string;
}
