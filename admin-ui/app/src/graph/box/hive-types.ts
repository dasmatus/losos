/* Made by scripts/graph.ts from backend/graphql/hive.graphql: change that. */

export interface Hive {
  /** hivemind answered. */
  on: boolean;
  /** This box shares its storage, so it may stand in for a paired box. */
  standby: boolean;
  key: string | null;
  peers: HivePeer[];
  /** The other boxes behind this network's edge gateway, which nobody had to pair. */
  pool: HivePooled[];
}

export interface HivePooled {
  name: string;
  /** Its key's fingerprint, 64 hex characters. */
  key: string;
}

export interface HiveStorage {
  on: boolean;
  /** ready, degraded or stalled. */
  state: string | null;
  thisBox: string | null;
  total: number | null;
  free: number | null;
  used: number | null;
  /** How many copies a volume is kept in. */
  copies: number | null;
  /** How much new data fits in that many copies. */
  room: number | null;
  boxes: HiveStorageBox[] | null;
  volumes: HiveStorageVolume[] | null;
}

export interface HiveStorageBox {
  name: string;
  /** It answered. */
  on: boolean;
  shares: boolean;
  /** Free bytes it offers for copies. */
  free: number;
  /** Bytes the copies on it take. */
  used: number;
  /** It is here through this network's edge gateway, and not paired. */
  pooled: boolean;
}

export interface HiveStorageVolume {
  name: string;
  account: string;
  size: number;
  boxes: string[];
  /** The boxes whose copy has every write. */
  current: string[];
  mountedOn: string | null;
  /** ready, degraded or stalled. */
  state: string;
}

export interface HivePeer {
  name: string;
  /** The address its link answers on, `ws://<name>:2334`. */
  url: string;
  /** Its key's fingerprint, 64 hex characters. */
  key: string;
  /** The edge has this box's people served there now. */
  moved: boolean;
}

export interface ShowHiveCode {
  code: string;
}

export interface PairHive {
  name: string | null;
}

export interface PairHiveInput {
  address: string;
  code: string;
}
