// Shared by the git hooks in this folder (pre-commit, pre-push, commit-msg).
// Imported, not run. The hooks replay CI's gates for the files a commit or a
// push touches, using .github/scripts/ci-changes.ts to pick the same lanes CI
// would, so a change that would turn main red is stopped on the machine that
// made it.
//
// What each hook runs is in its own header. Everything here is plumbing:
// finding the tools (cargo is the flake's pinned toolchain; bun comes from
// the flake when it is not on PATH), running one check with its output in a log file,
// and the summary at the end.
//
//   LOSOS_HOOKS_SKIP=name,name   skip these checks, by the names the hook
//                                prints; each skip is printed, never silent
//   LOSOS_HOOKS_VERBOSE=1        stream every check's output, not just a
//                                failing one's tail
//
// Logs: $(git rev-parse --git-common-dir)/losos-hooks/logs/<UTC time>-<hook>/,
// one file per check; the last 20 runs are kept.
//
// A check that passed is remembered against the tree it ran on (hook_tree,
// a git tree id), under losos-hooks/passed/, so pushing a commit whose tree
// pre-commit already checked does not run the same check twice. A tree id
// names the exact content, so a change anywhere runs everything again.

import { AsyncLocalStorage } from "node:async_hooks";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import {
  appendFileSync,
  closeSync,
  constants as fsConstants,
  existsSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import * as path from "node:path";
// Bun.spawnSync covers the synchronous git calls; the two long-running checks
// keep node's spawn, whose evented streams the log tailing is written against.
import { spawnSync } from "bun";

// ── Where things are ─────────────────────────────────────────────────────

function git(args: string[], opts: { cwd?: string; allowFail?: boolean } = {}): string {
  const p = spawnSync(["git", ...args], { cwd: opts.cwd });
  if (p.exitCode !== 0 && !opts.allowFail) {
    console.error(`git ${args.join(" ")} failed: ${(p.stderr?.toString() ?? "").trim()}`);
    process.exit(1);
  }
  return (p.stdout?.toString() ?? "").trim();
}

// The checkout the hook runs in. Rebound by pre-push when it checks a
// temporary worktree instead.
let hookRootDir = git(["rev-parse", "--show-toplevel"]);
const hookCommonDir = path.resolve(git(["rev-parse", "--git-common-dir"]));
const hookLogsBase = path.join(hookCommonDir, "losos-hooks/logs");
const hookPassedBase = path.join(hookCommonDir, "losos-hooks/passed");

/** The checkout the hook runs in. */
export function hookRoot(): string {
  return hookRootDir;
}

/** Point the hook at another checkout (pre-push's temporary worktree). */
export function setHookRoot(dir: string): void {
  hookRootDir = dir;
}

/** Set by a hook when what it checks is exactly one git tree. */
let hookTreeId = "";

/** Check the passed-marks of this tree (a git tree id). */
export function setHookTree(tree: string): void {
  hookTreeId = tree;
}

/** The flake of the tree being checked, or of the checkout given. A shallow
 *  clone, and a worktree of one, evaluates only with ?shallow=1. */
export function hookFlake(dir: string = hookRootDir): string {
  const shallow =
    spawnSync(["git", "-C", dir, "rev-parse", "--is-shallow-repository"])
      .stdout?.toString().trim() === "true";
  return `git+file://${dir}${shallow ? "?shallow=1" : ""}`;
}

// crates.json lists the workspace's crates and the gates on each
// (nix/check-crates.ts holds it to the workspace; devenv.nix reads it too).
// A path ending in /* is every child directory with a Cargo.toml. Read
// lazily: pre-push re-points hookRoot at a temporary worktree.
type Crate = { path: string; fmt: boolean; test: boolean };

function expandCrate(c: Crate): Crate[] {
  if (!c.path.endsWith("/*")) return [c];
  const parent = c.path.slice(0, -2);
  return readdirSync(path.join(hookRootDir, parent), { withFileTypes: true })
    .filter((e) => e.isDirectory() && existsSync(path.join(hookRootDir, parent, e.name, "Cargo.toml")))
    .map((e) => ({ ...c, path: `${parent}/${e.name}` }))
    .sort((a, b) => a.path.localeCompare(b.path));
}

function crateManifest(): Crate[] {
  return (JSON.parse(readFileSync(path.join(hookRootDir, "crates.json"), "utf8")) as {
    crates: Crate[];
  }).crates.flatMap(expandCrate);
}

/** Every linted crate, as devenv.nix's `linted` and CI's clippy job list them. */
export function hookCrates(): string[] {
  return crateManifest()
    .filter((c) => c.fmt)
    .map((c) => c.path);
}

// git exports the repository to its hooks: GIT_DIR (in a linked worktree)
// and GIT_INDEX_FILE (in pre-commit). The hook's own git calls want them; a
// check must not see them. A test that makes a repository of its own (the
// backend's text search, config repo and forge suites) would otherwise
// commit into, and reconfigure, the repository being checked.
export const hookGitEnv = [
  "GIT_DIR",
  "GIT_WORK_TREE",
  "GIT_INDEX_FILE",
  "GIT_COMMON_DIR",
  "GIT_PREFIX",
  "GIT_OBJECT_DIRECTORY",
  "GIT_ALTERNATE_OBJECT_DIRECTORIES",
  "GIT_NAMESPACE",
];

/** Drop the repository variables git exported to this hook, for good. */
export function unexportGit(): void {
  for (const k of hookGitEnv) delete process.env[k];
}

function envWithoutGit(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const k of hookGitEnv) delete env[k];
  return env;
}

// ── The run summary ──────────────────────────────────────────────────────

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

// ── Running one check ────────────────────────────────────────────────────

const verbose = process.env.LOSOS_HOOKS_VERBOSE === "1";

// While a check runs, its output goes to that check's own log. Outside a
// check (the lane picker, the summary) output goes to the hook's own
// streams. AsyncLocalStorage, not a module-global, because checks run
// concurrently (runParallel); every spawn inside a check writes to that
// check's log no matter how many checks are in flight. `name` is the
// check's name as printed.
const checkSink = new AsyncLocalStorage<{ log: string; name: string }>();

function toLog(line: string): void {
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
function spawnC(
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
function captureC(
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
function q(s: string): string {
  return /^[A-Za-z0-9_@%+=:,./-]+$/.test(s)
    ? s
    : `"${s.replace(/([\\"$`])/g, "\\$1")}"`;
}

export type CheckFn = (...args: string[]) => number | Promise<number>;

/** One check run() has handled: its name, how it ended, the exit code
 *  (null when skipped or cached), how long it took in milliseconds, and
 *  the SHA-256 hex digest of its log file (null when skipped or cached).
 *  A later step puts these into a signed proof; recorded for now. */
export type HookRecord = {
  name: string;
  status: "passed" | "failed" | "skipped" | "cached";
  exit: number | null;
  durationMs: number;
  outputSha256: string | null;
};

/** Every check run() has handled since hookStart(), in completion order. */
export const hookRecords: HookRecord[] = [];

function sha256File(file: string): string {
  return createHash("sha256").update(readFileSync(file)).digest("hex");
}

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
    hookSkipped.push(name);
    hookRecords.push({ name, status: "skipped", exit: null, durationMs: 0, outputSha256: null });
    return;
  }
  const file = name.replaceAll("/", "_");
  const log = path.join(hookLogDir, `${file}.log`);
  let mark: string | null = null;
  if (hookTreeId) {
    mark = path.join(hookPassedBase, hookTreeId, file);
    if (existsSync(mark)) {
      console.log(
        `  ✓ ${name} (passed on this tree before: ${readFileSync(mark, "utf8").trim()})`,
      );
      hookPassed.push(name);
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
    hookPassed.push(name);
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
    hookFailed.push(name);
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

// ── Shapes a commit message must have ─────────────────────────────────────

/** A line that credits an AI session or tool; commit-msg refuses it and
 *  pre-push's `commits` check scans every commit message for it. */
export const attributionLine =
  /^(co-authored-by|generated[- ]with):|claude\.ai\/code\/session_/i;

/** A conventional commit subject: type, optional scope, optional breaking
 *  marker, colon, then a space and something. `Revert "…"` subjects are
 *  accepted separately. */
export const conventionalSubject = /^[a-z0-9][a-z0-9\/._-]*(\([^)]+\))?!?: \S/;

// ── The lanes CI would run ───────────────────────────────────────────────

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
  const argv = toolArgv("bun", "bun", [path.join(hookRootDir, ".github/scripts/ci-changes.ts")]);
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

// ── The crates a change reaches ──────────────────────────────────────────

/** The crates a set of changed files reaches, its dependents included: a crate
 *  that depends on another by path is linted and tested with it, as CI does
 *  by running every crate. */
export function hookCratesFor(files: string): string[] {
  const want = new Set<string>();
  for (const f of files.split("\n").filter(Boolean)) {
    for (const c of hookCrates()) {
      if (f.startsWith(`${c}/`)) want.add(c);
    }
    if (f.startsWith("backend/access/")) {
      want.add("backend");
      want.add("edge/registrar");
      want.add("edge/vercel");
      want.add("admin-ui/tui");
    }
    if (f.startsWith("backend/plugins/")) want.add("backend");
    if (f === "Cargo.toml" || f === "Cargo.lock") for (const c of hookCrates()) want.add(c); // the workspace's
    if (f.startsWith("edge/registrar/")) want.add("edge/vercel");
    // speedrun's two crates keep no tests of their own: speedrun-tests has them.
    if (
      f.startsWith("tools/speedrun/speedrun/") ||
      f.startsWith("tools/speedrun/speedrun-core/")
    ) {
      want.add("tools/speedrun/speedrun-tests");
    }
    if (f === "modules/overrides.nix") want.add("backend");
    if (
      f.startsWith("admin-ui/app/src/i18n/") ||
      f === "admin-ui/app/src/styles/tokens.css" ||
      f === "admin-ui/app/src/screens/settings/panes.ts" ||
      f === "admin-ui/themes/brand/salmon-128.png"
    ) {
      want.add("admin-ui/tui");
    }
  }
  // The backend crate's path dependencies live inside it.
  if (want.has("backend/access")) want.add("backend");
  return hookCrates().filter((c) => want.has(c));
}

// ── Finding the tools ────────────────────────────────────────────────────

function findOnPath(prog: string): string | null {
  for (const dir of (process.env.PATH ?? "").split(":")) {
    if (!dir) continue;
    const p = path.join(dir, prog);
    try {
      const st = statSync(p);
      if (st.isFile() && (st.mode & fsConstants.X_OK) !== 0) return p;
    } catch {
      // not here
    }
  }
  return null;
}

// cargo from the flake's pinned toolchain, the rustc CI lints, tests and
// ships with: the one on PATH inside devenv or nix develop, else the flake's
// CI shell. A cargo from elsewhere (rustup) is a different compiler, and its
// clippy can disagree with CI's; it is used only when there is no nix.
export async function hookCargo(args: string[]): Promise<number> {
  const found = findOnPath("cargo");
  if (found?.startsWith("/nix/store/")) return spawnC(["cargo", ...args]);
  if (findOnPath("nix")) {
    // `cargo clippy` resolves rustc (and, via rustup, cargo-clippy can pick
    // rustup's clippy-driver) from the environment it inherits; on a machine
    // with rustup installed it can silently use the rustup toolchain instead
    // of the flake's, which misses targets such as wasm32-unknown-unknown and
    // differs in version. Pin RUSTC and invoke the flake's cargo-clippy
    // directly for clippy runs.
    const prog = args[0] === "clippy" ? "cargo-clippy" : "cargo";
    return spawnC([
      "nix",
      "develop",
      `${hookFlake()}#ci`,
      "-c",
      "bash",
      "-c",
      'export RUSTC="$(command -v rustc)"; exec "$@"',
      prog,
      prog,
      ...args,
    ]);
  }
  if (found) {
    console.error(`note: ${found} is not the flake's toolchain; CI may disagree`);
    return spawnC(["cargo", ...args]);
  }
  console.error("cargo is not on PATH and nix is not installed: enter devenv shell or nix develop");
  return 127;
}

// The argv that runs a program from the flake's nixpkgs when it is not on
// PATH, or null when there is no way to run it.
function toolArgv(prog: string, attr: string, args: string[]): string[] | null {
  if (findOnPath(prog)) return [prog, ...args];
  if (findOnPath("nix"))
    return ["nix", "shell", "--inputs-from", hookFlake(), `nixpkgs#${attr}`, "-c", prog, ...args];
  return null;
}

/** hook_tool <program> <nixpkgs attribute> <args…>: a program from the
 *  flake's nixpkgs when it is not on PATH. */
export async function hookTool(prog: string, attr: string, ...args: string[]): Promise<number> {
  const argv = toolArgv(prog, attr, args);
  if (!argv) {
    console.error(`${prog} is not on PATH and nix is not installed`);
    return 127;
  }
  return spawnC(argv);
}

export function hookBun(args: string[]): Promise<number> {
  return hookTool("bun", "bun", ...args);
}

/** bend, the law gate's compiler (`bend PROOF.bend`, nix/bend.nix). It is
 *  not in nixpkgs, so only the devenv shell — which the flake environment
 *  pins at 2.0.40 — puts it on PATH; a caller finding null here fails the
 *  check loudly instead of passing it silently. A bend installed by hand
 *  with the upstream script may be newer than the pin and disagree with
 *  the flake's gate. */
export function hookBendArgv(args: string[]): string[] | null {
  const found = findOnPath("bend");
  return found ? [found, ...args] : null;
}

/** The one message a check prints when nix it builds or evaluates the
 *  flake with is not on PATH. `check` is the check's name. */
function nixMissingMessage(check: string): string {
  return (
    `nix is not installed: ${check} builds or evaluates the flake; ` +
    "enter `devenv shell` or `nix develop` (https://nixos.org/download) and push again"
  );
}

/** The check currently running, when called from inside one. */
function currentCheckName(): string {
  return checkSink.getStore()?.name ?? "check";
}

/** A check that runs `argv` with nix: when nix is not on PATH it fails
 *  loudly with exit 127 and the nix-missing message naming this check,
 *  never silently passes. */
export function hookNix(argv: string[]): CheckFn {
  return async () => {
    if (!findOnPath("nix")) {
      toLog(nixMissingMessage(currentCheckName()));
      return 127;
    }
    return spawnC(argv);
  };
}

/** The eval and build checks need nix itself. */
export function hookNeedNix(): number {
  if (!findOnPath("nix")) {
    console.error(nixMissingMessage(currentCheckName()));
    return 127;
  }
  return 0;
}

// Make the flake's GitHub-hosted inputs resolvable where GitHub's tarball
// endpoint is not (a proxy that allows git but not codeload): fetch the
// locked rev over git and add it to the store under the locked NAR hash.
// A no-op where the inputs fetch normally or are already in the store.
export async function hookInputs(): Promise<number> {
  if (!findOnPath("python3")) return 0;
  return spawnC(["python3", path.join(hookRootDir, "nix/hooks/flake-inputs.py"), hookRootDir]);
}

// For check functions that spawn more subprocesses of their own (pre-push's
// vm_run): the same log plumbing run() uses.
export const spawnForCheck = spawnC;
export const captureForCheck = captureC;
export const logLine = toLog;

// ── Whole gates ──────────────────────────────────────────────────────────

/** rustfmt --check over the whole workspace, as CI's clippy job does on a PR. */
export function hookFmtAll(): Promise<number> {
  return hookCargo(["fmt", "--all", "--check"]);
}

/** The eval lane: CI's eval job, every step of it. */
export async function hookEvalChecks(): Promise<void> {
  await run("flake-inputs", hookInputs);
  await run("check-flake", async () => {
    if (hookNeedNix() !== 0) return 127;
    return hookBun([path.join(hookRootDir, "nix/check-flake.ts")]);
  });
  for (const cfg of ["install", "iso", "edge-gateway"]) {
    await run(
      `eval-${cfg}`,
      hookNix([
        "nix",
        "eval",
        "--raw",
        `${hookFlake()}#nixosConfigurations.${cfg}.config.system.build.toplevel.drvPath`,
      ]),
    );
  }
  await run(
    "eval-iso-image",
    hookNix([
      "nix",
      "path-info",
      "--derivation",
      `${hookFlake()}#nixosConfigurations.iso.config.system.build.isoImage`,
    ]),
  );
  await run("eval-edge-qcow2", hookNix(["nix", "path-info", "--derivation", `${hookFlake()}#losos-disk-edge-qcow2`]));
}
