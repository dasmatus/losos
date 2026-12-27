/* Made by scripts/graph.ts from backend/graphql/unlock-server.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Change } from "./box-types";
import type { UnlockServer, UnlockServerSetInput } from "./unlock-server-types";

/** The Tang server the box asks at every start before its disk opens. */
export function unlockServer<T = UnlockServer>(options: AskOptions = {}): Promise<T> {
  return box.ask("unlockServer", "query unlockServer { unlockServer { available installed url thumbprint inUse } }", {}, options);
}

/** Open the disk only while this Tang server answers. Seals the disk key to it and rebuilds. */
export function unlockServerSet<T = Change>(given: { input: UnlockServerSetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("unlockServerSet", "mutation unlockServerSet($input: UnlockServerSetInput!) { unlockServerSet(input: $input) { job commit } }", given, options);
}

/** Open the disk with the TPM chip alone again, and rebuild. */
export function unlockServerClear<T = Change>(options: AskOptions = {}): Promise<T> {
  return box.ask("unlockServerClear", "mutation unlockServerClear { unlockServerClear { job commit } }", {}, options);
}
