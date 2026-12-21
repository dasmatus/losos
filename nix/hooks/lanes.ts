// The lanes CI would run for the changed files, and the lane tests the
// hooks use to decide which of their checks to run.

import * as path from "node:path";
import { captureC } from "./spawn.ts";
import { hookRoot } from "./state.ts";
import { toolArgv } from "./tools.ts";

/** The lanes CI would run for the changed files, as ci-changes.ts prints
 *  them (`<lane>=true|false`, plus its own `full` and `reason`). */
export const lanes: Record<string, boolean> = {};

/** Whether a lane runs; a lane nobody set is off. */
export function laneOn(name: string): boolean {
  return lanes[name] === true;
}

/** Feed the changed files to .github/scripts/ci-changes.ts and slurp its
 *  `key=true` lines into the lanes record. */
export async function hookLanes(files: string): Promise<void> {
  const argv = toolArgv("bun", "bun", [path.join(hookRoot(), ".github/scripts/ci-changes.ts")]);
  if (!argv) return;
  const out = await captureC(argv, { input: files });
  if (!out) return;
  for (const line of out.stdout.split("\n")) {
    const eq = line.indexOf("=");
    if (eq <= 0) continue;
    const value = line.slice(eq + 1);
    if (value === "true" || value === "false") lanes[line.slice(0, eq)] = value === "true";
  }
}
