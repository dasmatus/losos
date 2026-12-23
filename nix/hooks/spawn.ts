// Spawning a check's commands and getting their output into that check's log.
// Output outside a check goes to the hook's own streams.

import { AsyncLocalStorage } from "node:async_hooks";
import { spawn } from "node:child_process";
import { appendFileSync, closeSync, openSync } from "node:fs";
import { envWithoutGit } from "./env.ts";

const verbose = process.env.LOSOS_HOOKS_VERBOSE === "1";

// While a check runs, its output goes to that check's own log. Outside a
// check (the lane picker, the summary) output goes to the hook's own
// streams. AsyncLocalStorage, not a module-global, because checks run
// concurrently (runParallel); every spawn inside a check writes to that
// check's log no matter how many checks are in flight. `name` is the
// check's name as printed.
export const checkSink = new AsyncLocalStorage<{ log: string; name: string }>();

export function toLog(line: string): void {
  const sink = checkSink.getStore();
  if (sink) {
    appendFileSync(sink.log, line + "\n");
    if (verbose) process.stdout.write(line + "\n");
  } else {
    console.log(line);
  }
}

/** Spawn a command as part of a check: its output into the check's log
 *  (streamed too when LOSOS_HOOKS_VERBOSE=1), without git's repository
 *  variables. Outside a check, output is inherited. */
export function spawnC(
  argv: string[],
  opts: { cwd?: string; input?: string } = {},
): Promise<number> {
  return new Promise((resolveP) => {
    const sink = checkSink.getStore() ?? null;
    const strip = sink !== null;
    const child = spawn(argv[0], argv.slice(1), {
      cwd: opts.cwd,
      env: strip ? envWithoutGit() : process.env,
      stdio: [opts.input !== undefined ? "pipe" : "inherit", "pipe", "pipe"],
    });
    if (opts.input !== undefined) child.stdin.end(opts.input);
    const logFd = sink ? openSync(sink.log, "a") : null;
    const tee = (chunk: Buffer) => {
      if (logFd !== null) {
        appendFileSync(logFd, chunk);
        if (verbose) process.stdout.write(chunk);
      } else {
        process.stdout.write(chunk);
      }
    };
    child.stdout.on("data", tee);
    child.stderr.on("data", tee);
    child.on("error", (e) => {
      tee(Buffer.from(`${e.message}\n`));
      resolveP(127);
    });
    child.on("close", (code) => {
      if (logFd !== null) closeSync(logFd);
      resolveP(code ?? 1);
    });
  });
}

/** Spawn a command whose stdout is captured (stderr still reaches the log
 *  or the terminal). Returns null when the command fails. */
export function captureC(
  argv: string[],
  opts: { cwd?: string; input?: string } = {},
): Promise<{ status: number; stdout: string } | null> {
  return new Promise((resolveP) => {
    const sink = checkSink.getStore() ?? null;
    const child = spawn(argv[0], argv.slice(1), {
      cwd: opts.cwd,
      env: sink ? envWithoutGit() : process.env,
      stdio: [opts.input !== undefined ? "pipe" : "inherit", "pipe", "pipe"],
    });
    if (opts.input !== undefined) child.stdin.end(opts.input);
    const logFd = sink ? openSync(sink.log, "a") : null;
    let out = "";
    child.stdout.on("data", (d: Buffer) => (out += d.toString()));
    child.stderr.on("data", (d: Buffer) => {
      if (logFd !== null) {
        appendFileSync(logFd, d);
        if (verbose) process.stderr.write(d);
      } else {
        process.stderr.write(d);
      }
    });
    child.on("error", () => resolveP(null));
    child.on("close", (code) => {
      if (logFd !== null) closeSync(logFd);
      resolveP(code === 0 ? { status: 0, stdout: out } : null);
    });
  });
}

// A readable quoting for the logged command, in place of printf %q.
export function q(s: string): string {
  return /^[A-Za-z0-9_@%+=:,./-]+$/.test(s)
    ? s
    : `"${s.replace(/([\\"$`])/g, "\\$1")}"`;
}

// For check functions that spawn more subprocesses of their own (pre-push's
// vm_run): the same log plumbing run() uses.
export const spawnForCheck = spawnC;
export const captureForCheck = captureC;
export const logLine = toLog;
