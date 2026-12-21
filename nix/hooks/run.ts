// run() and runParallel(): one check with its output in its own log, and
// several checks at once. See lib.ts's header for the knobs.

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import * as path from "node:path";
import { hookRecords, sha256File } from "./records.ts";
import { checkSink, q, spawnC } from "./spawn.ts";
import { currentHookTree } from "./state.ts";
import {
  currentLogDir,
  hookSkipping,
  passedBase,
  recordFailed,
  recordPassed,
  recordSkipped,
} from "./summary.ts";

export type CheckFn = (...args: string[]) => number | Promise<number>;

/** run <name> <command…>: one check, its output in <logdir>/<name>.log,
 *  without git's repository variables. The command is an argv array, or a
 *  function (its own spawns go through spawnC and land in the same log). */
export async function run(
  name: string,
  cmd: string[] | CheckFn,
  ...args: string[]
): Promise<void> {
  if (hookSkipping(name)) {
    console.log(`  - ${name}: SKIPPED (LOSOS_HOOKS_SKIP)`);
    recordSkipped(name);
    hookRecords.push({ name, status: "skipped", exit: null, durationMs: 0, outputSha256: null });
    return;
  }
  const file = name.replaceAll("/", "_");
  const log = path.join(currentLogDir(), `${file}.log`);
  let mark: string | null = null;
  const tree = currentHookTree();
  if (tree) {
    mark = path.join(passedBase(), tree, file);
    if (existsSync(mark)) {
      console.log(
        `  ✓ ${name} (passed on this tree before: ${readFileSync(mark, "utf8").trim()})`,
      );
      recordPassed(name);
      hookRecords.push({ name, status: "cached", exit: null, durationMs: 0, outputSha256: null });
      return;
    }
  }
  const t0Ms = Date.now();
  console.log(`  … ${name}`);
  const shown = Array.isArray(cmd) ? cmd : [cmd.name, ...args];
  writeFileSync(log, `# ${name}\n# in ${process.cwd()}\n# ${shown.map(q).join(" ")} \n`);
  const sink = { log, name };
  const rc = Array.isArray(cmd)
    ? await checkSink.run(sink, () => spawnC(cmd))
    : await checkSink.run(sink, async () => await cmd(...args));
  const durationMs = Date.now() - t0Ms;
  const dt = Math.floor(durationMs / 1000);
  if (rc === 0) {
    console.log(`  ✓ ${name} (${dt}s)`);
    recordPassed(name);
    hookRecords.push({
      name,
      status: "passed",
      exit: 0,
      durationMs,
      outputSha256: sha256File(log),
    });
    if (mark) {
      mkdirSync(path.dirname(mark), { recursive: true });
      writeFileSync(mark, `${log}\n`);
    }
  } else {
    console.log(`  ✗ ${name} (${dt}s, exit ${rc}): ${log}`);
    const tail = readFileSync(log, "utf8").split("\n").slice(-40);
    for (const line of tail) console.error(`      ${line}`);
    recordFailed(name);
    hookRecords.push({
      name,
      status: "failed",
      exit: rc,
      durationMs,
      outputSha256: sha256File(log),
    });
  }
}

/** Several checks at once, each in its own log: run() per check, run
 *  together. Output interleaves on the terminal; the logs and the
 *  hookRecords stay per check. Order of completion, not of listing. */
export async function runParallel(
  checks: Array<[string, string[] | CheckFn, ...string[]]>,
): Promise<void> {
  await Promise.all(checks.map(([name, cmd, ...args]) => run(name, cmd, ...args)));
}
