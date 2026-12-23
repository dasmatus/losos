// Shared by the git hooks in this folder (pre-commit, pre-push, commit-msg).
// Imported, not run. The hooks replay CI's gates for the files a commit or a
// push touches, using .github/scripts/ci-changes.ts to pick the same lanes CI
// would, so a change that would turn main red is stopped on the machine that
// made it.
//
// What each hook runs is in its own header. This module re-exports the
// plumbing from the focused modules beside it: state, env, records, spawn,
// summary, run, crates, messages, lanes, tools, nix and gates.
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

export { hookRoot, setHookRoot, setHookTree, hookFlake } from "./state.ts";
export { hookGitEnv, unexportGit } from "./env.ts";
export { type HookRecord, hookRecords } from "./records.ts";
export {
  addSkipped,
  hookFinish,
  hookLogdir,
  hookSkipping,
  hookStart,
  hookSummary,
} from "./summary.ts";
export { type CheckFn, run, runParallel } from "./run.ts";
export { captureForCheck, logLine, spawnForCheck } from "./spawn.ts";
export { hookCrates, hookCratesFor } from "./crates.ts";
export { attributionLine, conventionalSubject } from "./messages.ts";
export { hookLanes, laneOn, lanes } from "./lanes.ts";
export {
  hookBendArgv,
  hookBun,
  hookCargo,
  hookInputs,
  hookTool,
} from "./tools.ts";
export { hookNeedNix, hookNix } from "./nix.ts";
export { hookEvalChecks, hookFmtAll } from "./gates.ts";
