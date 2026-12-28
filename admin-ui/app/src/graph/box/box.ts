/* Made by scripts/graph.ts from backend/graphql/box.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Change, FactoryReset, Grow, ModeChangeInput, Settings, State, Status, Storage, StorageDiskAdd, StorageDiskAddInput, StorageDisks } from "./box-types";

/** The box's state: storage mode, the rebuild running and its last result. */
export function boxState<T = State>(options: AskOptions = {}): Promise<T> {
  return box.ask("boxState", "query boxState { boxState { mode sharing } }", {}, options);
}

/** The box's main settings as the panes show them. */
export function settings<T = Settings>(options: AskOptions = {}): Promise<T> {
  return box.ask("settings", "query settings { settings { sharingMyStorage sharingLocally hostName gpuEnable proxyEnable clusterEnable shareCompute computeWindowStart computeWindowEnd hardeningMalloc hardeningNosmt hardeningUsbguard } }", {}, options);
}

/** How the box is doing: storage, sharing, the mesh, health and the last update. */
export function boxStatus<T = Status>(options: AskOptions = {}): Promise<T> {
  return box.ask("boxStatus", "query boxStatus { boxStatus { state progress message job } }", {}, options);
}

/** The size of the encrypted storage, how much is used, and the reserve storage_grow would claim. */
export function storage<T = Storage>(options: AskOptions = {}): Promise<T> {
  return box.ask("storage", "query storage { storage { totalBytes usedBytes reserveBytes } }", {}, options);
}

/** The disks in the box and what each holds. */
export function storageDisks<T = StorageDisks>(options: AskOptions = {}): Promise<T> {
  return box.ask("storageDisks", "query storageDisks { storageDisks { disks { path name sizeBytes model serial blank reason refusal { code table found at } } } }", {}, options);
}

/** Grow the encrypted storage into the reserve, online. */
export function storageGrow<T = Grow>(options: AskOptions = {}): Promise<T> {
  return box.ask("storageGrow", "mutation storageGrow { storageGrow { grew beforeBytes afterBytes claimedBytes } }", {}, options);
}

/** Format a disk and add it to the box's storage. */
export function storageDiskAdd<T = StorageDiskAdd>(given: { input: StorageDiskAddInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("storageDiskAdd", "mutation storageDiskAdd($input: StorageDiskAddInput!) { storageDiskAdd(input: $input) { added grow { grew beforeBytes afterBytes claimedBytes } } }", given, options);
}

/** Switch the box's storage between local and mesh, which rebuilds the box. */
export function storageModeChange<T = Change>(given: { input: ModeChangeInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("storageModeChange", "mutation storageModeChange($input: ModeChangeInput!) { storageModeChange(input: $input) { job commit } }", given, options);
}

/** Replace the box's overrides.nix and rebuild. Every line must name a declared, writable losos.* option; read options_list first. */
export function settingsApply<T = Change>(given: { text: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("settingsApply", "mutation settingsApply($text: String!) { settingsApply(text: $text) { job commit } }", given, options);
}

/** Reset the box's settings to the factory defaults and rebuild. */
export function factoryReset<T = FactoryReset>(options: AskOptions = {}): Promise<T> {
  return box.ask("factoryReset", "mutation factoryReset { factoryReset { job reset commit } }", {}, options);
}
