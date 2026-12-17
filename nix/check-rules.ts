#!/usr/bin/env bun
// check-rules: the code rules Bun cannot check on its own, for TypeScript.
// Rust has its own gate, cargo losos-rules (tools/cargo-losos-rules).
//
//   bun nix/check-rules.ts              check every tracked source file
//   bun nix/check-rules.ts FILE...      check only these (the pre-commit hook)
//   bun nix/check-rules.ts --update     lower the baseline after a cleanup
//
// Two rules, so a person can read and keep this code without an AI: a doc
// comment is at most five lines, and there are no constants, only enums
// (SCREAMING_CASE top-level consts). nix/code-rules/scan.ts counts each.
//
// The files that already broke a rule when it came in are listed in
// nix/code-rules.json with their counts. A count may fall and may stay,
// but never rise, and a file not listed must break none. `--update` lowers
// the counts and drops the files that now keep every rule; it never raises
// one and never adds a file. devenv's `check-rules`, the pre-commit hook
// and CI's `pins` job run it.
import { type Counts, Rule, ScriptScanner } from "./code-rules/scan.ts";

type Config = { exclude: string[]; baseline: Record<string, Counts> };

class RulesGate {
  readonly root = `${import.meta.dir}/../`;
  readonly configPath = `${this.root}nix/code-rules.json`;
  readonly script = new ScriptScanner();
  readonly found = new Map<string, Counts>();
  readonly broken: string[] = [];
  readonly grew: string[] = [];
  readonly fell: string[] = [];

  constructor(readonly config: Config) {}

  trackedFiles(): string[] {
    const p = Bun.spawnSync(["git", "ls-files", "-z"], { cwd: this.root });
    if (p.exitCode !== 0) throw new Error("git ls-files failed");
    return p.stdout.toString().split("\0").filter(Boolean);
  }

  isChecked(path: string): boolean {
    if (!/\.(ts|tsx)$/.test(path) || path.endsWith(".d.ts")) return false;
    return !this.config.exclude.some((pattern) => new RegExp(pattern).test(path));
  }

  async scanFile(path: string): Promise<Counts | null> {
    const file = Bun.file(`${this.root}${path}`);
    if (!(await file.exists())) return null;
    const text = await file.text();
    return this.script.scan(text);
  }

  compare(path: string, counts: Counts): void {
    const recorded = this.config.baseline[path] ?? {};
    for (const rule of Object.values(Rule)) {
      const now = counts[rule] ?? 0;
      const was = recorded[rule] ?? 0;
      if (this.config.baseline[path] === undefined && now > 0) {
        this.broken.push(`  ${path}: ${now} × ${rule}`);
      } else if (now > was) this.grew.push(`  ${path}: ${now} × ${rule}, was ${was}`);
      else if (now < was) this.fell.push(`  ${path}: ${now} × ${rule}, recorded ${was}`);
    }
  }

  async checkAll(paths: string[]): Promise<void> {
    for (const path of paths.filter((p) => this.isChecked(p))) {
      const counts = await this.scanFile(path);
      if (counts === null) continue;
      this.found.set(path, counts);
      this.compare(path, counts);
    }
  }

  async lowerBaseline(): Promise<void> {
    const next: Record<string, Counts> = {};
    for (const [path, recorded] of Object.entries(this.config.baseline)) {
      const counts = this.found.get(path) ?? {};
      const kept: Counts = {};
      for (const rule of Object.values(Rule)) {
        const lowest = Math.min(counts[rule] ?? 0, recorded[rule] ?? 0);
        if (lowest > 0) kept[rule] = lowest;
      }
      if (Object.keys(kept).length > 0) next[path] = kept;
    }
    const dropped = Object.keys(this.config.baseline).length - Object.keys(next).length;
    this.config.baseline = next;
    await Bun.write(this.configPath, `${JSON.stringify(this.config, null, 2)}\n`);
    console.log(`check-rules: baseline lowered, ${dropped} file(s) dropped, ${Object.keys(next).length} left`);
  }

  report(): boolean {
    if (this.broken.length > 0) {
      console.error("check-rules: these files break a code rule (.claude/CLAUDE.md, Rules):");
      console.error(this.broken.join("\n"));
    }
    if (this.grew.length > 0) {
      console.error("check-rules: these files already broke a rule and now break it more:");
      console.error(this.grew.join("\n"));
    }
    if (this.fell.length > 0) {
      console.log("check-rules: these counts fell; run `bun nix/check-rules.ts --update`:");
      console.log(this.fell.join("\n"));
    }
    if (this.broken.length > 0 || this.grew.length > 0) return false;
    const left = Object.keys(this.config.baseline).length;
    console.log(`check-rules: ${this.found.size} files checked, ${left} baselined and not getting worse`);
    return true;
  }

  async run(args: string[]): Promise<void> {
    const named = args.filter((a) => !a.startsWith("--"));
    const update = args.includes("--update");
    if (update && named.length > 0) {
      throw new Error("check-rules: --update reads the whole tree; give it no files");
    }
    await this.checkAll(named.length > 0 ? named : this.trackedFiles());
    if (update) return this.lowerBaseline();
    if (!this.report()) throw new Error("check-rules: code rules broken; see above");
  }
}

const config = (await Bun.file(`${import.meta.dir}/code-rules.json`).json()) as Config;
await new RulesGate(config).run(Bun.argv.slice(2));
