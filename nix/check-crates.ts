#!/usr/bin/env bun
// check-crates: crates.json and the Cargo workspace name the same crates.
//
//   bun nix/check-crates.ts
//
// Every Rust crate here is a member of one workspace (Cargo.toml at the
// root, one Cargo.lock). crates.json says which gates cover each crate;
// devenv.nix and the git hooks read it, so a crate it forgets is linted
// and tested nowhere. devenv's `check-crates`, the pre-commit hook (when
// crates.json or a Cargo.toml is staged) and CI's `pins` job run this.
//
//   every crates.json path (a path with a *: each match with a Cargo.toml) is a
//   workspace member with a Cargo.toml
//   every workspace member is covered by crates.json
//   every tracked Cargo.toml but the root's is a workspace member, or is in
//   the root's `exclude`
//   every member forbids unsafe code: it takes the workspace's lints
//   (`[lints] workspace = true`), or, until it passes clippy's pedantic set,
//   says `unsafe_code = "forbid"` under its own `[lints.rust]`
//   the root carries the one Cargo.lock, and no crate carries its own
//   every member takes the workspace's version, which is the release in
//   nix/version.nix, in Cargo.toml, Cargo.lock and the app's tauri.conf.json
//   Cargo.lock has every crate its dependency lists name by version

import { CrateVersion } from "../.github/scripts/crate-version.ts";
import { readVersion } from "../.github/scripts/sync-version.ts";
import { WorkspaceMembers } from "../.github/scripts/workspace-members.ts";

type Crate = { path: string; fmt: boolean; test: boolean; why?: string };

const root = `${import.meta.dir}/../`;
const errors: string[] = [];

const exists = (path: string): Promise<boolean> => Bun.file(`${root}${path}`).exists();

function tracked(pattern: string): string[] {
  const p = Bun.spawnSync(["git", "ls-files", "-z", pattern], { cwd: root });
  if (p.exitCode !== 0) throw new Error("git ls-files failed; run this inside a checkout");
  return p.stdout.toString().split("\0").filter(Boolean);
}

const rootToml = await Bun.file(`${root}Cargo.toml`).text();
const workspace = WorkspaceMembers.read(rootToml);
const manifests = tracked("*Cargo.toml").filter((f) => f !== "Cargo.toml");
const manifestDirs = manifests.map((f) => f.slice(0, -"/Cargo.toml".length)).filter((dir) => !workspace.excludes(dir));

/** The crate directories one path names, in crates.json or the workspace's `members`. */
function expand(path: string): string[] {
  if (!path.includes("*")) return [path];
  const glob = new Bun.Glob(path);
  return manifestDirs.filter((d) => glob.match(d));
}

/** `[lints] workspace = true`, or `unsafe_code = "forbid"` in its own `[lints.rust]`. */
function forbidsUnsafe(toml: string): boolean {
  if (/^\[lints\]\nworkspace = true$/m.test(toml)) return true;
  const own = toml.match(/^\[lints\.rust\]\n((?:[^[].*\n?)*)/m);
  return own !== null && /^unsafe_code = "forbid"$/m.test(own[1]);
}

const crates = ((await Bun.file(`${root}crates.json`).json()) as { crates: Crate[] }).crates;
if (!Array.isArray(crates) || crates.length === 0) throw new Error("crates.json has no `crates` array");

// The workspace's members, read from the root manifest.
const block = rootToml.match(/^members\s*=\s*\[([^\]]*)\]/m);
if (!block) throw new Error("Cargo.toml has no workspace `members` list");
// A path with a * is every directory it matches that has a Cargo.toml.
const listed = [...block[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
const members = new Set(listed.flatMap((entry) => entry.includes("*")
  ? [...new Bun.Glob(`${entry}/Cargo.toml`).scanSync(root)].map((file) => file.replace(/\/Cargo\.toml$/, ""))
  : [entry]));

const covered = new Set<string>();
for (const c of crates) {
  if (typeof c.path !== "string" || c.path.length === 0) {
    errors.push("an entry without a `path`");
    continue;
  }
  if (typeof c.fmt !== "boolean" || typeof c.test !== "boolean") {
    errors.push(`${c.path} needs boolean "fmt" and "test"`);
  }
  const dirs = expand(c.path);
  if (dirs.length === 0) errors.push(`${c.path} names no crate`);
  for (const dir of dirs) {
    if (covered.has(dir)) errors.push(`${dir} is listed twice`);
    covered.add(dir);
    if (!(await exists(`${dir}/Cargo.toml`))) errors.push(`${dir}/Cargo.toml is missing`);
    if (!members.has(dir)) errors.push(`${dir} is not a member of the workspace in Cargo.toml`);
    else if (!forbidsUnsafe(await Bun.file(`${root}${dir}/Cargo.toml`).text()))
      errors.push(`${dir}/Cargo.toml neither takes the workspace's lints nor forbids unsafe_code`);
  }
}

for (const m of members) {
  if (!covered.has(m)) errors.push(`workspace member ${m} is not covered by crates.json`);
}
for (const dir of manifestDirs) {
  if (!members.has(dir)) errors.push(`${dir}/Cargo.toml is not a member of the workspace`);
}
if (!(await exists("Cargo.lock"))) errors.push("the workspace's Cargo.lock is missing");
for (const lock of tracked("*Cargo.lock")) {
  if (lock !== "Cargo.lock") errors.push(`${lock}: the workspace has one lock, at the root`);
}

const release = CrateVersion.fromTag(readVersion(await Bun.file(`${root}nix/version.nix`).text()));
const shared = CrateVersion.ofWorkspace(rootToml);
if (shared !== release) errors.push(`Cargo.toml's workspace version is ${shared}, and nix/version.nix says ${release}`);
const app = CrateVersion.ofApp(await Bun.file(`${root}admin-ui/app/src-tauri/tauri.conf.json`).text());
if (app !== release) errors.push(`tauri.conf.json says ${app}, and nix/version.nix says ${release}`);
const lock = await Bun.file(`${root}Cargo.lock`).text();
for (const missing of CrateVersion.missingInLock(lock)) errors.push(`Cargo.lock asks for ${missing}, which it does not have; run \`cargo update --workspace\``);
const locked = CrateVersion.ofLock(lock);
for (const dir of manifestDirs) {
  const toml = await Bun.file(`${root}${dir}/Cargo.toml`).text();
  if (!CrateVersion.inherits(toml)) errors.push(`${dir}/Cargo.toml needs \`version.workspace = true\``);
  const name = CrateVersion.packageName(toml);
  if (locked.get(name) !== release) errors.push(`Cargo.lock has ${name} at ${locked.get(name)}, not ${release}; run \`cargo update --workspace\``);
}

if (errors.length > 0) {
  throw new Error(`crates.json and the workspace disagree:\n${errors.map((e) => `  ${e}`).join("\n")}`);
}

console.log(`crates.json covers the workspace (${crates.length} entries, ${covered.size} crates)`);
