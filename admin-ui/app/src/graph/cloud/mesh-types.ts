/* Made by scripts/graph.ts from backend/graphql-cloud/mesh.graphql: change that. */

export interface Document {
  name: string;
  /** The owner's login, or their name for a file on another box. */
  owner: string;
  /** For a file on another box: the owner's address. */
  ownerAddress: string | null;
  /** The box that holds the file. */
  box: string;
  /** `none`, `read` or `edit`. */
  perm: string;
  /** Whether the file is on another box. */
  remote: boolean;
  /** For a file on another box: whether that box is linked now. */
  linked: boolean | null;
  me: DocumentPerson;
}

export interface DocumentPerson {
  name: string;
  address: string;
}

export interface MeshBox {
  name: string;
  key: string;
  me: string;
}

export interface ShareSent {
  id: string;
  owner: string;
  ownerAddress: string;
  ownerName: string;
  fileId: number;
  name: string;
  folder: boolean;
  /** `eva@kitchenbox.local`. */
  recipient: string;
  remote: string;
  perm: string;
  /** `unsent`, `pending`, `accepted` or `declined`. */
  state: string;
  /** Unix seconds. */
  created: number;
}

export interface ShareReceived {
  id: string;
  remote: string;
  ownerRemote: string;
  ownerName: string;
  recipient: string;
  name: string;
  /** The file's or folder's id on the owner's box. */
  fileId: number;
  folder: boolean;
  /** Bytes. */
  size: number;
  perm: string;
  /** `pending`, `accepted` or `declined`. */
  state: string;
  /** Unix seconds. */
  created: number;
  /** Edited here while the other box was out of reach. */
  unsynced: boolean;
}

export interface ShareEntry {
  id: number;
  name: string;
  folder: boolean;
  /** Bytes. */
  size: number;
  etag: string;
  parent: number | null;
}

export interface ShareCreateInput {
  fileId: number;
  /** `eva@kitchenbox.local`. */
  to: string;
  perm: string;
}

export interface ShareUpdateInput {
  perm: string;
}
