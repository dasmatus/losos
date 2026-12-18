#!/usr/bin/env bun
// check-lines: every source file stays within 200 lines.
//
//   bun nix/check-lines.ts              check every tracked file
//   bun nix/check-lines.ts FILE...      check only these (the pre-commit hook)
//   bun nix/check-lines.ts --update     lower the baseline after a split
//
// A file a person can read in one sitting is a file a person can maintain
// without help, so no source file in this repository is longer than the
// limit in nix/line-limit.json. Prose, data, translations, lock files,
// vendored code and binaries are left out by its `exclude` patterns.
//
// The files that were already too long when the rule came in are listed in
// the baseline with the length they had then. Such a file may shrink and
// may stay as it is, but it may not grow: a change that needs more room in
// one of them splits it first. After a split, `--update` lowers the
// recorded lengths and drops the files that now fit, so the list only ever
// gets shorter. `--update` never raises a length and never adds a file.
//
// devenv's `check-lines`, the pre-commit hook and CI's `pins` job run it.

type Config = {
  limit: number;
  exclude: string[];
  baseline: Record<string, number>;
};

const root = `${import.meta.dir}/../`;
const configPath = `${root}nix/line-limit.json`;
const config = (await Bun.file(configPath).json()) as Config;
const excluded = config.exclude.map((p) => new RegExp(p));

const args = Bun.argv.slice(2);
const update = args.includes("--update");
const named = args.filter((a) => !a.startsWith("--"));

function tracked(): string[] {
  const p = Bun.spawnSync(["git", "ls-files", "-z"], { cwd: root });
  if (p.exitCode !== 0) throw new Error("git ls-files failed");
  return p.stdout.toString().split("\0").filter(Boolean);
}

// The number of lines as `wc -l` would count them, plus a last line that
// has no newline. null for a binary file (a NUL in its first 8 KiB) or a
// path that is not a regular file (a deleted file the hook was handed).
async function countLines(path: string): Promise<number | null> {
  const file = Bun.file(`${root}${path}`);
  if (!(await file.exists())) return null;
  const bytes = new Uint8Array(await file.arrayBuffer());
  if (bytes.subarray(0, 8192).includes(0)) return null;
  let lines = 0;
  for (const b of bytes) if (b === 10) lines++;
  if (bytes.length > 0 && bytes[bytes.length - 1] !== 10) lines++;
  return lines;
}

const isExcluded = (path: string): boolean => excluded.some((re) => re.test(path));

const paths = (named.length > 0 ? named : tracked()).filter((p) => !isExcluded(p));

const tooLong: string[] = [];
const grew: string[] = [];
const shrank: string[] = [];
const lengths = new Map<string, number>();

for (const path of paths) {
  const lines = await countLines(path);
  if (lines === null) continue;
  lengths.set(path, lines);
  const recorded = config.baseline[path];
  if (recorded === undefined) {
    if (lines > config.limit) tooLong.push(`  ${path}: ${lines} lines`);
  } else if (lines > recorded) {
    grew.push(`  ${path}: ${lines} lines, was ${recorded}`);
  } else if (lines < recorded) {
    shrank.push(`  ${path}: ${lines} lines, recorded ${recorded}`);
  }
}

if (update) {
  if (named.length > 0) {
    throw new Error("check-lines: --update reads the whole tree; give it no files");
  }
  const next: Record<string, number> = {};
  for (const [path, recorded] of Object.entries(config.baseline)) {
    const lines = lengths.get(path);
    if (lines === undefined || lines <= config.limit) continue;
    next[path] = Math.min(lines, recorded);
  }
  const dropped = Object.keys(config.baseline).length - Object.keys(next).length;
  config.baseline = next;
  await Bun.write(configPath, `${JSON.stringify(config, null, 2)}\n`);
  console.log(`check-lines: baseline updated, ${dropped} file(s) dropped, ${Object.keys(next).length} left`);
}

if (!update && tooLong.length > 0) {
  console.error(`check-lines: these files are over ${config.limit} lines.`);
  console.error("Split each into modules with one clear job and a name that says it:");
  console.error(tooLong.join("\n"));
}
if (!update && grew.length > 0) {
  console.error("check-lines: these files were already too long and grew.");
  console.error("Split the part you are changing out of them instead of adding to them:");
  console.error(grew.join("\n"));
}
if (!update && shrank.length > 0) {
  console.log("check-lines: these files got shorter; run `bun nix/check-lines.ts --update`");
  console.log("to lower their recorded length so they cannot grow back:");
  console.log(shrank.join("\n"));
}
if (!update && (tooLong.length > 0 || grew.length > 0)) {
  throw new Error("check-lines: files over the limit; see above");
}

const left = Object.keys(config.baseline).length;
console.log(`check-lines: ${lengths.size} files checked, ${left} still over ${config.limit} lines and not growing`);
