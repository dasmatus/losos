#!/usr/bin/env bun
// Keep nix/version.nix on the newest release tag.
//
//   bun .github/scripts/sync-version.ts              open (or refresh) the pull request that moves the file
//   bun .github/scripts/sync-version.ts --dry-run    show what would change, change nothing
//   bun .github/scripts/sync-version.ts --write      update the file in the working tree, no commit
//
// The file cannot be committed to main directly: main's ruleset asks every
// commit for the `result` status check and a CodeQL result, which nothing
// can provide for a commit that has never been on a branch, so GitHub
// refused the bot's createCommitOnBranch with "Code scanning is waiting for
// results from CodeQL" and the file stayed behind for weeks. A pull request
// from `bot/version-<tag>` gets both, and auto-merge lands it when they
// pass.
//
// Only nix/version.nix is written. The crate and package manifests keep
// their own versions: a rewritten Cargo.toml version without the matching
// Cargo.lock lines fails every `--frozen` build.

import { readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

export const FILE = "nix/version.nix";
export const TAG_SHAPE = /^v[0-9]+(\.[0-9]+)*$/;
export const BRANCH_PREFIX = "bot/version-";

type Run = { status: number | null; stdout: string; stderr: string };

function run(cmd: string[], opts: { input?: string; allowFail?: boolean; env?: Record<string, string> } = {}): Run {
  const p = spawnSync(cmd[0], cmd.slice(1), {
    input: opts.input,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    env: { ...process.env, ...(opts.env ?? {}) },
  });
  if (p.error) throw p.error;
  if (p.status !== 0 && !opts.allowFail) {
    throw new Error(`${cmd.join(" ")} failed: ${(p.stderr || p.stdout).trim()}`);
  }
  return { status: p.status, stdout: p.stdout, stderr: p.stderr };
}

/** Release tags, oldest first: numeric fields compare as numbers. */
export function versionSort(tags: string[]): string[] {
  return [...tags].sort((a, b) => {
    const pa = a.replace(/^v/, "").split(".");
    const pb = b.replace(/^v/, "").split(".");
    const n = Math.max(pa.length, pb.length);
    for (let i = 0; i < n; i++) {
      const x = Number(pa[i] ?? "0");
      const y = Number(pb[i] ?? "0");
      if (x !== y) return x - y;
    }
    return 0;
  });
}

/** The newest release tag among `refs` (git ls-remote lines), or "". */
export function newestTag(refs: string): string {
  const tags = refs
    .split("\n")
    .map((l) => l.replace(/.*refs\/tags\//, "").trim())
    .filter((t) => TAG_SHAPE.test(t));
  return versionSort(tags).at(-1) ?? "";
}

/** The quoted value of version.nix, or "". */
export function readVersion(text: string): string {
  return text.match(/^"(.*)"$/m)?.[1] ?? "";
}

/** version.nix with its value replaced. */
export function withVersion(text: string, tag: string): string {
  return text.replace(/^".*"$/m, `"${tag}"`);
}

/**
 * What to do about `current` given the newest tag: `keep` when the file
 * already names it or is ahead of it, else `move`.
 */
export function decide(current: string, newest: string): "keep" | "move" {
  if (!newest) return "keep";
  if (current === newest) return "keep";
  if (current && TAG_SHAPE.test(current) && versionSort([current, newest]).at(-1) === current) return "keep";
  return "move";
}

function main(): void {
  const arg = Bun.argv[2] ?? "";
  let mode: "pr" | "dry" | "write" = "pr";
  if (arg === "--dry-run") mode = "dry";
  else if (arg === "--write") mode = "write";
  else if (arg !== "") {
    process.stderr.write("usage: sync-version.ts [--dry-run|--write]\n");
    process.exit(2);
  }

  const top = run(["git", "rev-parse", "--show-toplevel"]).stdout.trim();
  process.chdir(top);

  const newest = newestTag(run(["git", "ls-remote", "--tags", "--refs", "origin", "v*"]).stdout);
  if (!newest) {
    console.log("no release tag on the remote; nothing to do");
    return;
  }
  const text = readFileSync(FILE, "utf8");
  const current = readVersion(text);
  if (decide(current, newest) === "keep") {
    console.log(current === newest ? `${FILE} already says ${newest}` : `${FILE} says ${current}, ahead of the newest tag ${newest}; leaving it`);
    return;
  }
  console.log(`${FILE}: ${current || "nothing"} -> ${newest}`);
  const next = withVersion(text, newest);

  if (mode === "dry") {
    process.stdout.write(run(["diff", "-u", "--label", `a/${FILE}`, "--label", `b/${FILE}`, FILE, "-"], { input: next, allowFail: true }).stdout);
    return;
  }
  writeFileSync(FILE, next);
  if (mode === "write") {
    console.log(`wrote ${newest} to ${FILE}`);
    return;
  }

  // Pull request mode. The branch is named by the tag, so a second run for
  // the same tag refreshes the same branch and pull request, and a newer
  // tag closes the older tag's pull request.
  const repo = Bun.env.REPO ?? "";
  const base = Bun.env.DEFAULT_BRANCH || "main";
  const token = Bun.env.GH_TOKEN ?? "";
  if (!repo || !token) throw new Error("REPO and GH_TOKEN must be set in pull request mode");
  const branch = `${BRANCH_PREFIX}${newest}`;
  const headline = `Set the LosOS version to ${newest}`;
  const body = [
    `${newest} is the newest release tag, and \`${FILE}\` said ${current || "nothing"}.`,
    "The boot menus, the boot screen, os-release, the console banners and `losos --version` show this file,",
    "and installed boxes build from it, so it follows the tag. Opened by `version.yml`;",
    "`.github/scripts/sync-version.ts` writes it.",
    "",
    "## Screenshots",
    "",
    "No visible change beyond the version string the box already shows for a release tag.",
    "",
    "## Tested",
    "",
    "The pull request's own CI run.",
  ].join("\n");

  run(["git", "config", "user.name", "github-actions[bot]"]);
  run(["git", "config", "user.email", "41898282+github-actions[bot]@users.noreply.github.com"]);
  run(["git", "checkout", "-q", "-B", branch]);
  run(["git", "add", FILE]);
  run(["git", "commit", "-q", "-m", headline]);
  const auth = Buffer.from(`x-access-token:${token}`).toString("base64");
  // The branch is the bot's own: a stale copy from an earlier run is
  // replaced. Not --force-with-lease: the checkout fetched main alone, so
  // with no remote-tracking ref for the branch the lease refuses a branch
  // an earlier run left behind. The empty extraheader first clears the one
  // actions/checkout persisted: with both, git sends two Authorization
  // headers and GitHub answers 400 "Duplicate header".
  let personal = Bun.env.HAS_PUSH_TOKEN === "true";
  const pushed = run(["git", "-c", "http.https://github.com/.extraheader=", "-c", `http.https://github.com/.extraheader=AUTHORIZATION: basic ${auth}`, "push", "-q", "--force", "origin", `HEAD:refs/heads/${branch}`], { allowFail: true });
  if (pushed.status !== 0) {
    // An expired or revoked LOCKFILE_UPDATE_TOKEN answers 401, which git
    // reports as "could not read Username". Push with the workflow's own
    // token instead (the one actions/checkout persisted) and use it for gh
    // as well, so the tag still gets its pull request.
    const fallback = Bun.env.WORKFLOW_TOKEN ?? "";
    if (!personal || !fallback) throw new Error(`push to ${branch} failed: ${(pushed.stderr || pushed.stdout).trim()}`);
    console.log("::warning::LOCKFILE_UPDATE_TOKEN was refused (expired or revoked?); pushing with the workflow token");
    run(["git", "push", "-q", "--force", "origin", `HEAD:refs/heads/${branch}`]);
    process.env.GH_TOKEN = fallback;
    personal = false;
  }

  const open = run(["gh", "pr", "list", "--repo", repo, "--base", base, "--head", branch, "--state", "open", "--json", "number,url", "--jq", ".[0].url // empty"]).stdout.trim();
  let url = open;
  if (!url) {
    url = run(["gh", "pr", "create", "--repo", repo, "--base", base, "--head", branch, "--title", headline, "--body", body]).stdout.trim();
    console.log(`opened ${url}`);
  } else {
    console.log(`refreshed ${url}`);
  }
  // A push made with GITHUB_TOKEN starts no workflow, so start the checks
  // the pull request needs. With a personal token the push already did.
  if (!personal) {
    run(["gh", "workflow", "run", "ci.yml", "--repo", repo, "--ref", branch], { allowFail: true });
  }
  // Land it once the ruleset is satisfied. Refused when auto-merge is off
  // or the checks are already known; the pull request then waits for a person.
  const merge = run(["gh", "pr", "merge", "--repo", repo, "--auto", "--squash", url], { allowFail: true });
  if (merge.status !== 0) console.log(`auto-merge not armed: ${(merge.stderr || merge.stdout).trim()}`);

  // An older tag's pull request is replaced by this one.
  const older = run(["gh", "pr", "list", "--repo", repo, "--base", base, "--state", "open", "--json", "number,headRefName", "--jq", `.[] | select(.headRefName | startswith("${BRANCH_PREFIX}")) | select(.headRefName != "${branch}") | .number`]).stdout.trim();
  for (const n of older.split("\n").map((s) => s.trim()).filter(Boolean)) {
    run(["gh", "pr", "close", "--repo", repo, n, "--comment", `Replaced by ${url}.`], { allowFail: true });
  }
}

if (import.meta.main) {
  try {
    main();
  } catch (e) {
    process.stderr.write(`::error::${e instanceof Error ? e.message : String(e)}\n`);
    process.exit(1);
  }
}
