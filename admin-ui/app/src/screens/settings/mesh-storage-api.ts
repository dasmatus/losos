/* The Storage page's Combined storage section reads GET /api/hive/storage
 * (backend/plugins/hive, backend/volumes-core/src/survey.rs): what this box and
 * the other boxes it reaches keep for each other, asked of each one now. */

import { hiveStorage } from "@/graph/box/hive";

/** ready: every copy has every write; degraded: a majority
 *  answers, so writes go on; stalled: too few do, and writes wait. */
export type StorageState = "ready" | "degraded" | "stalled";

export interface StorageBox {
  name: string;
  on: boolean;
  shares: boolean;
  /** Free bytes it offers for copies. */
  free: number;
  /** Bytes the copies on it take. */
  used: number;
  /** It is here through the edge gateway, and not paired. */
  pooled: boolean;
}

export interface StorageVolume {
  name: string;
  account: string;
  size: number;
  boxes: string[];
  /** The boxes whose copy has every write. */
  current: string[];
  mountedOn: string | null;
  state: StorageState;
}

export interface CombinedStorage {
  on: true;
  state: StorageState;
  thisBox: string;
  total: number;
  free: number;
  used: number;
  copies: number;
  /** How much new data fits in that many copies. */
  room: number;
  boxes: StorageBox[];
  volumes: StorageVolume[];
}

/** GET /api/hive/storage; `{ on: false }` on a box that is not in the mesh. */
export function getMeshStorage(signal?: AbortSignal): Promise<CombinedStorage | { on: false }> {
  return hiveStorage<CombinedStorage | { on: false }>({ signal });
}
