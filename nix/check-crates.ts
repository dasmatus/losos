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
//   every crates.json path (a /* path: each child with a Cargo.toml) is a
//   workspace member with a Cargo.toml
//   every workspace member is covered by crates.json
//   every tracked Cargo.toml but the root's is a workspace member
//   every member forbids unsafe code: it takes the workspace's lints
//   (`[lints] workspace = true`), or, until it passes clippy's pedantic set,
//   says `unsafe_code = "forbid"` under its own `[lints.rust]`
//   the root carries the one Cargo.lock, and no crate carries its own

type Crate = { path: string; fmt: boolean; test: boolean; why?: string };

const root = `${import.meta.dir}/../`;
const errors: string[] = [];

const exists = (path: string): Promise<boolean> => Bun.file(`${root}${path}`).exists();

function tracked(pattern: string): string[] {
  const p = Bun.spawnSync(["git", "ls-files", "-z", pattern], { cwd: root });
  if (p.exitCode !== 0) throw new Error("git ls-files failed; run this inside a checkout");
  return p.stdout.toString().split("\0").filter(Boolean);
}

const manifests = tracked("*Cargo.toml").filter((f) => f !== "Cargo.toml");
const manifestDirs = manifests.map((f) => f.slice(0, -"/Cargo.toml".length));

/** The crate directories one crates.json path names. */
function expand(path: string): string[] {
  if (!path.endsWith("/*")) return [path];
  const parent = path.slice(0, -1);
  return manifestDirs.filter((d) => d.startsWith(parent) && !d.slice(parent.length).includes("/"));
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
const rootToml = await Bun.file(`${root}Cargo.toml`).text();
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

if (errors.length > 0) {
  throw new Error(`crates.json and the workspace disagree:\n${errors.map((e) => `  ${e}`).join("\n")}`);
}

console.log(`crates.json covers the workspace (${crates.length} entries, ${covered.size} crates)`);
