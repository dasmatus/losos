/* Made by scripts/graph.ts from backend/graphql/chat-keys.graphql: change that. */

export interface ChatKeys {
  seals: Seal[];
}

export interface Seal {
  version: number;
  rpId: string;
  credentialId: string;
  salt: string;
  iv: string;
  ciphertext: string;
}

export interface ChatKeysInput {
  seal: SealInput;
  /** Drop every other seal, for a new recovery key. */
  fresh?: boolean | null;
}

export interface SealInput {
  version: number;
  rpId: string;
  credentialId: string;
  salt: string;
  iv: string;
  ciphertext: string;
}

export interface Deleted {
  deleted: boolean;
}
