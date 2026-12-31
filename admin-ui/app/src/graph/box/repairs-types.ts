/* Made by scripts/graph.ts from backend/graphql/repairs.graphql: change that. */

export interface Repairs {
  /** Whether repairs are on; they need the AI switch and their own. */
  enabled: boolean;
  /** Whether the box starts repairs by itself. */
  automatic: boolean;
  /** Questions the box may still ask today. */
  asksLeft: number;
  /** What keeps the box from asking now. */
  paused: RepairPause | null;
  models: RepairModel[];
  /** The service being repaired. */
  running: RepairTarget | null;
  /** The newest first. */
  attempts: RepairAttempt[];
}

export interface RepairPause {
  /** serviceLimit, boxLimit or modelLimit. */
  code: string;
  /** Unix seconds. */
  until: number;
}

export interface RepairModel {
  id: string;
  /** When a model at its limit is asked again, in unix seconds. */
  until: number | null;
}

export interface RepairTarget {
  /** app or service. */
  kind: string;
  id: string;
}

export interface RepairAttempt {
  kind: string;
  id: string;
  name: string;
  at: number;
  byHand: boolean;
  state: string;
  /** Why it ended as it did. */
  code: string;
  /** The image the reason is about. */
  image: string | null;
  model: string;
  cause: string;
  changes: RepairChange[];
  sources: string[];
}

export interface RepairChange {
  service: string | null;
  set: string;
  name: string;
  removed: boolean;
}

export interface RepairInput {
  /** app or service. */
  kind: string;
  id: string;
  /** The language the cause is written in, as its code. */
  lang?: string | null;
}
