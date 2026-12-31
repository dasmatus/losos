/* Settings › Mesh's Hive section talks to the hive plugin
 * (backend/plugins/hive): the boxes this one is paired with in hivemind,
 * whether the edge moved this box's people to one of them, and pairing. */

import { hiveCodeShow, hivePair, hiveStatus } from "@/graph/box/hive";

export interface HivePeer {
  name: string;
  /** The address its link answers on, `ws://<name>:2334`. */
  url: string;
  /** Its key's fingerprint, 64 hex characters. */
  key: string;
  /** The edge has this box's people served there now. */
  moved: boolean;
}

/** A box behind the same edge gateway, paired by no code. */
export interface HivePooled {
  name: string;
  key: string;
}

export interface HiveView {
  /** hivemind answered. */
  on: boolean;
  /** This box shares its storage, so it may stand in for a paired box. */
  standby: boolean;
  key: string | null;
  peers: HivePeer[];
  pool: HivePooled[];
}

/** GET /api/hive */
export function getHive(signal?: AbortSignal): Promise<HiveView> {
  return hiveStatus<HiveView>({ signal });
}

/** POST /api/hive/code: a code this box shows for ten minutes, once. */
export function showHiveCode(): Promise<{ code: string }> {
  return hiveCodeShow<{ code: string }>();
}

/** POST /api/hive/pair: the other box's name or address and its code. */
export function pairHive(address: string, code: string): Promise<{ name: string }> {
  return hivePair<{ name: string }>({ input: { address, code } });
}
