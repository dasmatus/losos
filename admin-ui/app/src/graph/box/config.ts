/* Made by scripts/graph.ts from backend/graphql/config.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Config, ConfigUpdate } from "./config-types";

/** The box's configuration repository as the History pane shows it. */
export function configHistory<T = Config>(options: AskOptions = {}): Promise<T> {
  return box.ask("configHistory", "query configHistory { configHistory { enabled repository { owner name url clone viaServer } head { sha branch } log { sha when subject } sync { state detail syncedAt remoteHead } upstream { url branch report { state detail syncedAt remoteHead } } mesh { hivemind box key trusted report { state detail syncedAt remoteHead } } } }", {}, options);
}

/** Sync the configuration with its LosOS Repos copy now; can push, fast-forward and rebuild. */
export function configSync<T = Config>(options: AskOptions = {}): Promise<T> {
  return box.ask("configSync", "mutation configSync { configSync { enabled repository { owner name url clone viaServer } head { sha branch } log { sha when subject } sync { state detail syncedAt remoteHead } upstream { url branch report { state detail syncedAt remoteHead } } mesh { hivemind box key trusted report { state detail syncedAt remoteHead } } } }", {}, options);
}

/** Update the box now from the published branch, as the nightly update does, and rebuild. */
export function configUpdateNow<T = ConfigUpdate>(options: AskOptions = {}): Promise<T> {
  return box.ask("configUpdateNow", "mutation configUpdateNow { configUpdateNow { job enabled repository { owner name url clone viaServer } head { sha branch } log { sha when subject } sync { state detail syncedAt remoteHead } upstream { url branch report { state detail syncedAt remoteHead } } mesh { hivemind box key trusted report { state detail syncedAt remoteHead } } } }", {}, options);
}
