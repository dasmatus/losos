/* Made by scripts/graph.ts from backend/graphql-cloud/account.graphql: change that. */

export interface Me {
  login: string;
  name: string;
  email: string;
  /** Bytes. */
  used: number;
  /** Bytes. */
  free: number;
  product: string;
}

export interface Trash {
  entries: Trashed[];
  days: number;
}

export interface Trashed {
  id: number;
  /** Where it was. */
  original: string;
  name: string;
  dir: boolean;
  /** Bytes. */
  size: number;
  /** Unix seconds. */
  deleted: number;
}

export interface TrashEmptied {
  /** How many things were deleted. */
  deleted: number;
}

export interface Devices {
  devices: Device[];
}

export interface Device {
  id: number;
  name: string;
  /** Unix seconds. */
  created: number;
  /** Unix seconds. */
  lastUsed: number;
}

export interface Connection {
  /** What the app calls itself. */
  client: string;
  /** Unix seconds. */
  created: number;
  granted: boolean;
}

export interface ConnectionGranted {
  granted: boolean;
}

export interface AppPassword {
  server: string;
  login: string;
  appPassword: string;
}

export interface Collections {
  collections: Collection[];
}

export interface Collection {
  /** `calendar` or `addressbook`. */
  kind: string;
  uri: string;
  name: string;
  color: string | null;
  components: string | null;
  count: number;
}

export interface TrashInput {
  id: number;
}

export interface AppPasswordCreateInput {
  client: string;
}
