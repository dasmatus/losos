/* Made by scripts/graph.ts from backend/graphql/options.graphql: change that. */

export interface Options {
  available: boolean;
  version: number;
  options: OptionDoc[];
  /** Assignments in overrides.nix for names the box declares no option for. */
  stray: OptionsStrayItem[];
  /** Prefixes left out of the document, with the reason. */
  excluded: unknown;
}

export interface OptionDoc {
  /** `losos.` is implied: 'cloud.trashDays'. */
  name: string;
  /** The first segment of the name, or 'general' for a top-level option. */
  group: string;
  editor: OptionEditor;
  /** The Nix type's own description. */
  nixType: string;
  description: string;
  default: unknown;
  defaultText: string | null;
  /** What the last rebuild merged — the value the box runs with. */
  current: unknown;
  /** A wrong value leaves the box unreachable or locked out: ask first. */
  danger: boolean;
  /** Who sets it at normal priority ('installer'), or null. */
  fixed: string | null;
  readOnly: boolean;
  /** Declared `visible = false`: settable, but not drawn on the pane. */
  hidden: boolean | null;
  /** The literal modules/overrides.nix assigns it, or null for none. */
  set: string | null;
  /** The bool option this one takes effect under; while that is off the pane shows this row as unavailable. */
  needs: string | null;
  /** The local edge gateway the box joined sets it for all its boxes. */
  managed: boolean;
  /** Managed, but with a value of its own on each box. */
  perBox: boolean | null;
  /** Why the gateway may not set it: updates, secrets, link, access, outside, folders or fixed. */
  ownerOnly: string | null;
}

export interface OptionEditor {
  kind: string;
  pattern: string | null;
  form: string | null;
  min: number | null;
  max: number | null;
  values: string[] | null;
  inner: OptionEditor | null;
  reason: string | null;
}

export interface OptionsStrayItem {
  key: string;
  value: string;
}

export interface SiteSettingsSetInput {
  /** Each name, such as cloud.trashDays, with a Nix literal in a string ('30', 'true'), or null. */
  set: unknown;
}
