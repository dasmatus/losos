#!/usr/bin/env bun
// Point this clone's git hooks at nix/hooks (pre-commit, commit-msg,
// pre-push).
//
//   bun nix/hooks/install.ts
//
// devenv's shell, `nix develop` and a Claude Code session in this repository
// run it on entry; anyone else runs it once. It sets `core.hooksPath` in this
// clone's config, which every worktree of the clone shares, and changes
// nothing else. `git config --unset core.hooksPath` undoes it.
import { spawnSync } from "bun";

const root = spawnSync(["git", "rev-parse", "--show-toplevel"]);
if (root.exitCode !== 0) process.exit(1);
process.chdir(root.stdout.toString().trim());

const current = spawnSync(["git", "config", "--get", "core.hooksPath"]);
if (current.stdout.toString().trim() !== "nix/hooks") {
  const set = spawnSync(["git", "config", "core.hooksPath", "nix/hooks"], { stdout: "inherit", stderr: "inherit" });
  if (set.exitCode !== 0) process.exit(set.exitCode);
  console.log("git hooks: nix/hooks (pre-commit, commit-msg, pre-push)");
}
