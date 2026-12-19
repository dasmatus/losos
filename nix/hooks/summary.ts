// The run summary: the log directory, the skip knob, and the passed, failed
// and skipped counters the hook prints at the end.

import { existsSync, mkdirSync, readdirSync, rmSync, statSync } from "node:fs";
import * as path from "node:path";
import { hookRecords } from "./records.ts";
import { hookLogsBase, hookPassedBase } from "./state.ts";

let hookName = "";
let hookLogDir = "";
let hookT0 = 0;
const hookPassed: string[] = [];
const hookFailed: string[] = [];
const hookSkipped: string[] = [];

function nowSec(): number {
  return Math.floor(Date.now() / 1000);
}

function utcStamp(): string {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  return (
    `${d.getUTCFullYear()}${p(d.getUTCMonth() + 1)}${p(d.getUTCDate())}` +
    `T${p(d.getUTCHours())}${p(d.getUTCMinutes())}${p(d.getUTCSeconds())}Z`
  );
}

/** Begin a hook run: a fresh log directory, the old ones pruned, the
 *  summary counters reset. */
export function hookStart(name: string): void {
  hookName = name;
  hookLogDir = path.join(hookLogsBase, `${utcStamp()}-${name}`);
  mkdirSync(hookLogDir, { recursive: true });
  // Keep the last 20 runs.
  const runs = readdirSync(hookLogsBase, { withFileTypes: true })
    .filter((e) => e.isDirectory())
    .map((e) => e.name)
    .sort();
  for (const old of runs.slice(0, Math.max(0, runs.length - 20)))
    rmSync(path.join(hookLogsBase, old), { recursive: true, force: true });
  // And what passed on trees not seen for a week.
  if (existsSync(hookPassedBase)) {
    const cutoff = Date.now() - 7 * 24 * 60 * 60 * 1000;
    for (const e of readdirSync(hookPassedBase)) {
      const p = path.join(hookPassedBase, e);
      try {
        if (statSync(p).mtimeMs < cutoff) rmSync(p, { recursive: true, force: true });
      } catch {
        // gone already
      }
    }
  }
  hookPassed.length = 0;
  hookFailed.length = 0;
  hookSkipped.length = 0;
  hookRecords.length = 0;
  hookT0 = nowSec();
  console.log(`losos ${name}: logs in ${hookLogDir}`);
}

/** Would this check be skipped? Honors LOSOS_HOOKS_SKIP. */
export function hookSkipping(name: string): boolean {
  const skip = `,${process.env.LOSOS_HOOKS_SKIP ?? ""},`;
  return skip.includes(`,${name},`) || skip.includes(",all,");
}

/** Count a check as skipped without running it (the VM tests' own knob). */
export function addSkipped(name: string): void {
  hookSkipped.push(name);
}

/** The current run's log directory. */
export function hookLogdir(): string {
  return hookLogDir;
}

/** Print the summary; the failure count, for callers that go on (pre-push
 *  checks several refs and cleans up between them). */
export function hookSummary(): number {
  const dt = nowSec() - hookT0;
  console.log(
    `losos ${hookName}: ${hookPassed.length} passed, ${hookFailed.length} failed, ` +
      `${hookSkipped.length} skipped in ${dt}s`,
  );
  if (hookFailed.length > 0) {
    console.error(`losos ${hookName}: refused. Failed: ${hookFailed.join(" ")}`);
    console.error(`  Full logs: ${hookLogDir}`);
    console.error(`  Fix them, or skip one on purpose with LOSOS_HOOKS_SKIP=<name>.`);
    return 1;
  }
  return 0;
}

/** End the hook run: print the summary and exit. */
export function hookFinish(): never {
  process.exit(hookSummary());
}

/** The current run's log directory, for run(). */
export function currentLogDir(): string {
  return hookLogDir;
}

/** Where a passed mark for the current tree goes. */
export function passedBase(): string {
  return hookPassedBase;
}

export function recordPassed(name: string): void {
  hookPassed.push(name);
}

export function recordFailed(name: string): void {
  hookFailed.push(name);
}

export function recordSkipped(name: string): void {
  hookSkipped.push(name);
}
