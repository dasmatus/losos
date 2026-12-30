/* Made by scripts/graph.ts from edge/graph/graphql-manage/fleet.graphql: change that. */

export interface Fleet {
  options: FleetOption[];
  boxes: FleetBox[];
}

export interface FleetBox {
  id: string;
  /** inStep, waiting (it has a change to take or is rebuilding), failed or offline. */
  state: string;
  /** Why it failed, in the box's own words. */
  message: string | null;
  /** Whether it has values of its own. */
  own: boolean;
}

export interface FleetBoxSettings {
  options: FleetOption[];
}

export interface FleetOption {
  /** `losos.` is implied: 'cloud.trashDays'. */
  name: string;
  /** The first segment of the name, or 'general' for a top-level option. */
  group: string;
  editor: FleetEditor;
  /** The Nix type's own description. */
  nixType: string;
  description: string;
  default: unknown;
  defaultText: string | null;
  /** What a box runs with. */
  current: unknown;
  /** A wrong value leaves a box unreachable or locked out: ask first. */
  danger: boolean;
  fixed: string | null;
  readOnly: boolean;
  hidden: boolean | null;
  /** The Nix literal, or null for the default. */
  set: string | null;
  /** The bool option this one takes effect under. */
  needs: string | null;
  /** Set on each box by itself. */
  perBox: boolean | null;
  /** Whether the gateway set it here. If not, each box keeps the value it has. */
  decided: boolean;
  /** Not decided, and the boxes have different values. */
  mixed: boolean;
}

export interface FleetEditor {
  kind: string;
  pattern: string | null;
  form: string | null;
  min: number | null;
  max: number | null;
  values: string[] | null;
  inner: FleetEditor | null;
  reason: string | null;
}

export interface FleetSetInput {
  /** Each name, such as cloud.trashDays, with a Nix literal in a string ('30', 'true'), or null for the default. */
  set?: unknown;
  /** Names the gateway no longer decides; each box keeps the value it has. */
  clear?: string[] | null;
}
