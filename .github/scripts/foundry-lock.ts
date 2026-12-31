#!/usr/bin/env bun
// Moves edge/contracts/foundry.lock to the newest release of each library.
//
//   bun .github/scripts/foundry-lock.ts
//
// `forge update` wants each library as a git submodule, and this repository
// has none: edge/contracts/test-payment.ts installs the version the lock
// names. So this reads the tags of the library's repository instead.

export type FoundryLock = Record<string, { tag: { name: string; rev: string } }>;

export class FoundryRelease {
  private constructor(
    private readonly name: string,
    private readonly commit: string,
  ) {}

  /** The newest vX.Y.Z in `git ls-remote --tags`. An annotated tag's second line, `^{}`, has its commit. */
  static newest(refs: string): FoundryRelease {
    const commits = new Map<string, string>();
    for (const [, commit, name, peeled] of refs.matchAll(/^([0-9a-f]{40})\trefs\/tags\/(v\d+\.\d+\.\d+)(\^\{\})?$/gm)) {
      if (peeled || !commits.has(name)) commits.set(name, commit);
    }
    const name = [...commits.keys()].sort(Bun.semver.order).at(-1);
    if (!name) throw new Error("the library has no release tag");
    return new FoundryRelease(name, commits.get(name) ?? "");
  }

  pin(): FoundryLock[string] {
    return { tag: { name: this.name, rev: this.commit } };
  }
}

export class FoundryLibrary {
  /** The repository of a library's folder. A new library needs its line here. */
  static repository(folder: string): string {
    if (folder === "lib/forge-std") return "foundry-rs/forge-std";
    throw new Error(`.github/scripts/foundry-lock.ts does not know the repository of ${folder}`);
  }
}

if (import.meta.main) {
  const path = "edge/contracts/foundry.lock";
  const lock = (await Bun.file(path).json()) as FoundryLock;
  for (const folder of Object.keys(lock)) {
    const address = `https://github.com/${FoundryLibrary.repository(folder)}`;
    lock[folder] = FoundryRelease.newest(await Bun.$`git ls-remote --tags ${address}`.text()).pin();
  }
  await Bun.write(path, JSON.stringify(lock, null, 2));
}
