// The version every crate of the workspace carries: the release in
// nix/version.nix, as Cargo spells it. The root Cargo.toml's
// [workspace.package] is the one place that says it, every member inherits
// it, and Cargo.lock repeats it once for each member. The LosOS app's
// tauri.conf.json names it too, for the files its bundlers make.
//
// sync-version.ts and stamp-version.ts move it; nix/check-crates.ts holds
// the tree to it.

export class CrateVersion {
  /** The release tag as a Cargo version: v0.8 is 0.8.0, v0.1.4.1 is 0.1.4. */
  static fromTag(tag: string): string {
    const parts = tag.replace(/^v/, "").split(".");
    return [0, 1, 2].map((place) => Number(parts[place] ?? "0")).join(".");
  }

  /** The version [workspace.package] names, or "" when it names none. */
  static ofWorkspace(root: string): string {
    return root.match(CrateVersion.workspaceLine())?.[2] ?? "";
  }

  static inherits(manifest: string): boolean {
    return /^version\.workspace = true\r?$/m.test(manifest);
  }

  static packageName(manifest: string): string {
    return manifest.match(/^\[package\]\r?\n(?:(?!\[)[^\n]*\n)*?name = "([^"]+)"/m)?.[1] ?? "";
  }

  /** The root manifest with the workspace's version replaced. */
  static inManifest(root: string, version: string): string {
    return root.replace(CrateVersion.workspaceLine(), `$1"${version}"`);
  }

  /** The names and versions of the lock's own crates: those with no source. */
  static ofLock(lock: string): Map<string, string> {
    const own = [...lock.matchAll(CrateVersion.lockEntry())].filter((entry) => entry[4] === undefined);
    return new Map(own.map((entry) => [entry[2] ?? "", entry[3] ?? ""]));
  }

  /** The lock with the version of the crates `names` replaced, also where a
   *  dependency list spells it out because another crate shares the name. */
  static inLock(lock: string, names: Set<string>, version: string): string {
    const own = CrateVersion.ofLock(lock);
    return lock
      .replace(CrateVersion.lockEntry(), (entry, head: string, name: string, _old, source?: string) =>
        source === undefined && names.has(name) ? `${head}"${version}"` : entry,
      )
      .replace(CrateVersion.lockMention(), (line, name: string, old: string) =>
        names.has(name) && own.get(name) === old ? ` "${name} ${version}"` : line,
      );
  }

  /** The dependencies, as "name version", that the lock has no crate for.
   *  Cargo refuses such a lock under `--locked`. */
  static missingInLock(lock: string): string[] {
    const crates = new Set([...lock.matchAll(CrateVersion.lockEntry())].map((entry) => `${entry[2]} ${entry[3]}`));
    const mentions = [...lock.matchAll(CrateVersion.lockMention())].map((line) => `${line[1]} ${line[2]}`);
    return [...new Set(mentions)].filter((mention) => !crates.has(mention));
  }

  /** The version tauri.conf.json gives the LosOS app, or "". */
  static ofApp(config: string): string {
    return config.match(CrateVersion.appLine())?.[2] ?? "";
  }

  static inApp(config: string, version: string): string {
    return config.replace(CrateVersion.appLine(), `$1"${version}"`);
  }

  private static appLine(): RegExp {
    return /^(  "version": )"([^"]*)"/m;
  }

  private static workspaceLine(): RegExp {
    return /^(\[workspace\.package\]\r?\n(?:(?!\[)[^\n]*\n)*?version = )"([^"]*)"/m;
  }

  private static lockMention(): RegExp {
    return /^ "([^" ]+) ([^" ]+)"/gm;
  }

  private static lockEntry(): RegExp {
    return /^(\[\[package\]\]\r?\nname = "([^"]+)"\r?\nversion = )"([^"]*)"(\r?\nsource = )?/gm;
  }
}
