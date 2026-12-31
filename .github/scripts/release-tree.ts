// The files of a checkout that name its release: nix/version.nix
// (flake/version.nix in tags older than the nix/ folder), the crates'
// Cargo.toml and Cargo.lock, and the LosOS app's tauri.conf.json.

import { CrateVersion } from "./crate-version.ts";
import { run } from "./run-command.ts";
import { withVersion } from "./sync-version.ts";
import { WorkspaceMembers } from "./workspace-members.ts";

export class ReleaseTree {
  private readonly written: string[] = [];

  /** `top` is the checkout's root. */
  constructor(private readonly top: string) {}

  /** Write `tag` everywhere, and return the files that changed. */
  async set(tag: string): Promise<string[]> {
    for (const path of ["nix/version.nix", "flake/version.nix"]) {
      if (!(await Bun.file(`${this.top}/${path}`).exists())) continue;
      await this.replace(path, (text) => withVersion(text, tag));
      break;
    }
    await this.setCrates(CrateVersion.fromTag(tag));
    return this.written;
  }

  // A tree older than the shared version has crates with versions of their
  // own; its lock and manifests stay as they were tagged. A crate outside
  // the workspace, such as a test's fixture, is not asked.
  private async setCrates(version: string): Promise<void> {
    const listed = run(["git", "-C", this.top, "ls-files", "*/Cargo.toml"]).stdout;
    const rootFile = Bun.file(`${this.top}/Cargo.toml`);
    const members = WorkspaceMembers.read((await rootFile.exists()) ? await rootFile.text() : "");
    const paths = listed.split("\n").filter((path) => members.has(path.replace(/\/Cargo\.toml$/, "")));
    const manifests = await Promise.all(paths.map((path) => Bun.file(`${this.top}/${path}`).text()));
    if (manifests.length === 0 || !manifests.every(CrateVersion.inherits)) {
      console.log("the crates of this tree have versions of their own; leaving them");
      return;
    }
    const names = new Set(manifests.map(CrateVersion.packageName));
    await this.replace("Cargo.toml", (text) => CrateVersion.inManifest(text, version));
    await this.replace("Cargo.lock", (text) => CrateVersion.inLock(text, names, version));
    await this.replace("admin-ui/app/src-tauri/tauri.conf.json", (text) => CrateVersion.inApp(text, version));
  }

  private async replace(path: string, change: (text: string) => string): Promise<void> {
    const file = Bun.file(`${this.top}/${path}`);
    const before = await file.text();
    const after = change(before);
    if (after === before) return;
    await Bun.write(file, after);
    this.written.push(path);
  }
}
