/* Made by scripts/graph.ts from backend/graphql/hive.graphql: change that. */

export interface Hive {
  /** hivemind answered. */
  on: boolean;
  /** This box shares its storage, so it may stand in for a paired box. */
  standby: boolean;
  key: string | null;
  peers: HivePeer[];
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
  name: string;
}

export interface PairHiveInput {
  address: string;
  code: string;
}
